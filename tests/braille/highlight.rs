// The navigation highlight (dots 7 & 8) for all braille codes.
use crate::common::*;
use anyhow::Result;
use libmathcat::interface::{get_braille, get_supported_braille_codes, set_mathml, set_preference, set_rules_dir};

fn init(code: &str, mathml: &str) -> Result<()> {
    return init_with_line_length(code, "0", mathml);
}

/// A matrix is laid out on several lines if 'line_length' isn't "0"
fn init_with_line_length(code: &str, line_length: &str, mathml: &str) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "en")?;
    set_preference("BrailleCode", code)?;
    set_preference("BrailleLineLength", line_length)?;
    set_mathml(mathml)?;
    return Ok(());
}

/// Get the braille with the element 'id' highlighted
fn highlighted_braille(style: &str, id: &str) -> Result<String> {
    set_preference("BrailleNavHighlight", style)?;
    return get_braille(id);
}

/// Remove dots 7 & 8 (the row separator "⣍" in some codes has them even if nothing is highlighted)
fn remove_dots(braille: &str) -> String {
    return braille.chars()
        .map(|ch| if ('⠀'..='⣿').contains(&ch) {char::from_u32(ch as u32 & 0x283F).unwrap()} else {ch})
        .collect();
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

/// The highlight doesn't change spatial braille either (the widths of the pieces and what touches a fence depend on the cleanup).
/// This checks every id, including those of the cells that canonicalization makes from a number in an mstack.
#[test]
fn highlight_does_not_change_spatial_braille() -> Result<()> {
    let exprs = [
        // text around the matrix, scripts, a letter next to a fence, minus signs (they stick out in UEB), an empty entry, and centering
        "<math><mi>A</mi><mo>=</mo><mrow><mo>[</mo><mtable>
            <mtr><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd><mtd><mrow><mo>-</mo><mn>13</mn></mrow></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mn>1000</mn></mtd><mtd></mtd><mtd><msub><mi>B</mi><mi>n</mi></msub></mtd></mtr></mtable><mo>]</mo></mrow><mo>.</mo></math>",
        // lined up on the decimal points
        "<math><mrow><mo>(</mo><mtable columnalign='decimalpoint'><mtr><mtd><mn>12.5</mn></mtd></mtr>
            <mtr><mtd><mrow><mo>-</mo><mn>3.25</mn></mrow></mtd></mtr></mtable><mo>)</mo></mrow></math>",
        // UEB uses a grade 1 passage because of the subscripts
        "<math><mrow><mo>|</mo><mtable><mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd></mtr>
            <mtr><mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd></mtr></mtable><mo>|</mo></mrow></math>",
        // a sign, a shorter number, and something that isn't part of the arrangement
        "<math><mstack><mn>456</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline length='4'/><msrow><mn>490</mn><mo>=</mo><mi>n</mi></msrow></mstack></math>",
        // a multiplication with partial products and decimal points
        "<math><mstack><mn>2.4</mn><msrow><mo>×</mo><mn>1.2</mn></msrow><msline/><mn>48</mn><mn>24</mn><msline/><mn>2.88</mn></mstack></math>",
        // words with spaces around them
        "<math><mstack><msrow><mn>3</mn><mtext>lb.</mtext><mn>12</mn><mtext>oz.</mtext></msrow>
            <msrow><mo>+</mo><mn>1</mn><mtext>lb.</mtext><mn>8</mn><mtext>oz.</mtext></msrow><msline/></mstack></math>",
        // a system of equations with its terms lined up, an empty entry, and a script before a sign and before the right brace
        "<math><mrow><mo>{</mo><mtable columnalign='right center right center right'>
            <mtr><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><msup><mi>b</mi><mn>2</mn></msup></mtd></mtr>
            <mtr><mtd></mtd><mtd></mtd><mtd><mn>15</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>3</mn></mtd></mtr></mtable><mo>}</mo></mrow></math>",
        // only the equals signs are lined up
        "<math><mtable columnalign='right left'><mtr><mtd><mn>3</mn><mi>x</mi><mo>-</mo><mi>A</mi></mtd><mtd><mo>=</mo><mn>10</mn></mtd></mtr>
            <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mn>2</mn></mtd></mtr></mtable></math>",
        // nested links in Nemeth
        "<math><mtable columnalign='right left'><mtr><mtd><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></mtd><mtd><mo>=</mo><mn>3</mn><mo>-</mo><mn>1</mn></mtd></mtr>
            <mtr><mtd></mtd><mtd><mo>=</mo><mn>2</mn></mtd></mtr></mtable></math>",
        // a computation with a separation line
        "<math><mtable columnalign='right left' rowlines='none solid'><mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>3</mn></mtd></mtr>
            <mtr><mtd><mi>x</mi><mo>-</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>1</mn></mtd></mtr>
            <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>=</mo><mn>4</mn></mtd></mtr></mtable></math>",
        // a piecewise function with a period after it
        "<math><mi>f</mi><mo>=</mo><mrow><mo>{</mo><mtable columnalign='left left'><mtr><mtd><mi>x</mi></mtd><mtd><mtext>if </mtext><mi>x</mi><mo>≥</mo><mn>0</mn></mtd></mtr>
            <mtr><mtd><mo>-</mo><mi>x</mi></mtd><mtd><mtext>otherwise</mtext></mtd></mtr></mtable></mrow><mo>.</mo></math>",
        // a table of data with a box, bold headings, guide dots, a blank entry, and numbers that are right justified
        "<math><mtable frame='solid' rowlines='solid' columnalign='right'>
            <mtr><mtd><mi mathvariant='bold'>n</mi></mtd><mtd><msup><mi mathvariant='bold'>n</mi><mn mathvariant='bold'>2</mn></msup></mtd><mtd><mi mathvariant='bold'>B</mi></mtd></mtr>
            <mtr><mtd><mn>1000</mn></mtd><mtd><mi>x</mi></mtd><mtd><mo>?</mo></mtd></mtr>
            <mtr><mtd><mi>k</mi></mtd><mtd></mtd><mtd><mo>-</mo><mn>12</mn></mtd></mtr></mtable></math>",
        // a table with totals, which are lined up on their decimal points
        "<math><mtable rowlines='none solid'><mtr><mtd><mi>a</mi></mtd><mtd><mn>12.5</mn></mtd></mtr>
            <mtr><mtd><mi>b</mi></mtd><mtd><mo>-</mo><mn>3.25</mn></mtd></mtr><mtr><mtd></mtd><mtd><mn>9.25</mn></mtd></mtr></mtable></math>",
        // a table with text before and after it, sub-headings, and a row heading for two rows
        "<math><mtext>a)</mtext><mtable><mtr><mtd rowspan='2'><mi>n</mi></mtd><mtd columnspan='2'><mi>A</mi></mtd></mtr>
            <mtr><mtd><mi>x</mi></mtd><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd></mtr>
            <mtr><mtd rowspan='2'><mn>12</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd></mtr>
            <mtr><mtd><mn>2</mn></mtd><mtd><mn>1000</mn></mtd></mtr></mtable><mtext>in cm</mtext></math>",
        // a labeled row that has only a label
        "<math><mtable><mtr><mtd><mi>x</mi><mo>=</mo><mn>2</mn></mtd></mtr><mlabeledtr><mtd><mn>1</mn></mtd></mlabeledtr></mtable></math>",
        // expressions that are split at an operation sign
        "<math><mtable><mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo><mn>3</mn><mi>y</mi></mtd></mtr>
            <mtr><mtd><mi>x</mi></mtd><mtd><mo>-</mo><mi>y</mi></mtd></mtr></mtable></math>",
    ];
    for (code, use_passage) in [("Nemeth", "true"), ("UEB", "true"), ("UEB", "false")] {
        for expr in exprs {
            init_with_line_length(code, "40", expr)?;
            set_preference("UEB_UseSpatialNumericPassage", use_passage)?;
            let normal = highlighted_braille("Off", "")?;
            assert!(normal.contains('\n'), "not spatial: code={code}, mathml={expr}");
            assert_eq!(normal.starts_with("⠰⠰⠰"), code == "UEB" && expr.contains("<mo>|"), "UEB passage: {normal}");
            let canonical = set_mathml(expr)?;          // the ids that are added are different each time
            let ids = canonical.split(" id='").skip(1).filter_map(|rest| rest.split('\'').next()).collect::<Vec<&str>>();
            assert!(ids.len() > 10, "{canonical}");
            for style in ["FirstChar", "EndPoints", "All"] {
                assert_ne!(normal, highlighted_braille(style, ids[0])?, "nothing is highlighted: code={code}, style={style}, mathml={expr}");
                for id in &ids {
                    let braille = highlighted_braille(style, id)?;
                    assert_eq!(normal, remove_dots(&braille), "code={code}, use_passage={use_passage}, style={style}, id={id}, mathml={canonical}");
                }
            }
        }
    }
    return Ok(());
}

/// The highlight of a matrix can start on one line and end on another. An indicator is highlighted with what it belongs to.
#[test]
fn highlight_cells_in_spatial_matrix() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mrow id='matrix'><mo>(</mo><mtable>
        <mtr id='row1'><mtd><msup id='power'><mi>x</mi><mn>2</mn></msup></mtd></mtr>
        <mtr id='row2'><mtd><mn id='number'>1000</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>";
    let tests = [
        // code, id, style, braille
        ("Nemeth", "", "Off",               "⠽⠀⠨⠅⠀⠠⠷⠭⠘⠆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⠠⠷⠼⠂⠴⠴⠴⠠⠾"),
        ("Nemeth", "matrix", "EndPoints",   "⠽⠀⠨⠅⠀⣠⠷⠭⠘⠆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⠠⠷⠼⠂⠴⠴⠴⠠⣾"),
        ("Nemeth", "matrix", "All",         "⠽⠀⠨⠅⠀⣠⣷⣭⣘⣆⣀⣀⣠⣾\n⣀⣀⣀⣀⣀⣠⣷⣼⣂⣴⣴⣴⣠⣾"),
        ("Nemeth", "matrix", "FirstChar",   "⠽⠀⠨⠅⠀⣠⠷⠭⠘⠆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⠠⠷⠼⠂⠴⠴⠴⠠⠾"),
        ("Nemeth", "row2", "EndPoints",     "⠽⠀⠨⠅⠀⠠⠷⠭⠘⠆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⣠⠷⠼⠂⠴⠴⠴⠠⣾"),
        // the baseline indicator, which would be the end, isn't used because the entry doesn't touch the fence
        ("Nemeth", "power", "EndPoints",    "⠽⠀⠨⠅⠀⠠⠷⣭⠘⣆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⠠⠷⠼⠂⠴⠴⠴⠠⠾"),
        ("Nemeth", "number", "All",         "⠽⠀⠨⠅⠀⠠⠷⠭⠘⠆⠀⠀⠠⠾\n⠀⠀⠀⠀⠀⠠⠷⣼⣂⣴⣴⣴⠠⠾"),
    ];
    for (code, id, style, expected) in tests {
        init_with_line_length(code, "40", expr)?;
        assert_eq!(expected, highlighted_braille(style, id)?, "code={code}, id={id}, style={style}");
    }
    return Ok(());
}

/// In an mstack, the cells of a row are cleaned up one by one, so the start and end of a row's highlight are in different pieces.
#[test]
fn highlight_cells_in_spatial_mstack() -> Result<()> {
    let expr = "<math><mstack id='stack'><mn id='first'>456</mn><msrow id='row'><mo id='plus'>+</mo><mn>34</mn></msrow>
        <msline/><mn>490</mn></mstack></math>";
    let tests = [
        // code, id, style, braille
        ("Nemeth", "", "Off",               "⠀⠀⠲⠢⠖\n⠀⠬⠀⠒⠲\n⠒⠒⠒⠒⠒⠒\n⠀⠀⠲⠔⠴"),
        ("Nemeth", "stack", "EndPoints",    "⠀⠀⣲⠢⠖\n⠀⠬⠀⠒⠲\n⠒⠒⠒⠒⠒⠒\n⠀⠀⠲⠔⣴"),
        ("Nemeth", "row", "EndPoints",      "⠀⠀⠲⠢⠖\n⠀⣬⠀⠒⣲\n⠒⠒⠒⠒⠒⠒\n⠀⠀⠲⠔⠴"),
        ("Nemeth", "row", "All",            "⠀⠀⠲⠢⠖\n⠀⣬⣀⣒⣲\n⠒⠒⠒⠒⠒⠒\n⠀⠀⠲⠔⠴"),
        ("UEB", "", "Off",                  "⠼⠼\n⠀⠀⠀⠀⠙⠑⠋\n⠀⠀⠐⠖⠀⠉⠙\n⠀⠀⠐⠒⠒⠒⠒\n⠀⠀⠀⠀⠙⠊⠚\n⠼⠄"),
        ("UEB", "stack", "EndPoints",       "⠼⠼\n⠀⠀⠀⠀⣙⠑⠋\n⠀⠀⠐⠖⠀⠉⠙\n⠀⠀⠐⠒⠒⠒⠒\n⠀⠀⠀⠀⠙⠊⣚\n⠼⠄"),
        ("UEB", "first", "EndPoints",       "⠼⠼\n⠀⠀⠀⠀⣙⠑⣋\n⠀⠀⠐⠖⠀⠉⠙\n⠀⠀⠐⠒⠒⠒⠒\n⠀⠀⠀⠀⠙⠊⠚\n⠼⠄"),
        ("UEB", "row", "FirstChar",         "⠼⠼\n⠀⠀⠀⠀⠙⠑⠋\n⠀⠀⣐⠖⠀⠉⠙\n⠀⠀⠐⠒⠒⠒⠒\n⠀⠀⠀⠀⠙⠊⠚\n⠼⠄"),
        ("UEB", "plus", "EndPoints",        "⠼⠼\n⠀⠀⠀⠀⠙⠑⠋\n⠀⠀⣐⣖⠀⠉⠙\n⠀⠀⠐⠒⠒⠒⠒\n⠀⠀⠀⠀⠙⠊⠚\n⠼⠄"),
    ];
    for (code, id, style, expected) in tests {
        init_with_line_length(code, "0", expr)?;     // an mstack is always spatial
        assert_eq!(expected, highlighted_braille(style, id)?, "code={code}, id={id}, style={style}");
    }
    return Ok(());
}
