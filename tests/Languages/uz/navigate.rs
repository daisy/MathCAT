//! Verify the shared navigation engine's speech and the nodes it reaches.

use anyhow::Result;
use crate::common::init_nav;
use libmathcat::interface::{
    do_navigate_command, get_navigation_mathml_id, get_spoken_text, get_supported_languages,
    get_supported_speech_styles, set_navigation_node, set_preference,
};

/// Language/style discovery works through the same public API as other languages.
#[test]
fn discovery_and_regional_preference() -> Result<()> {
    init_nav("uz", "<math><mn>12</mn></math>")?;
    assert!(get_supported_languages()?.iter().any(|code| code == "uz"));
    assert_eq!(get_supported_speech_styles("uz")?, ["SimpleSpeak"]);
    set_preference("Language", "uz-UZ")?;
    assert_eq!(get_spoken_text()?, "oʻn ikki");
    return Ok(());
}

/// Zoom into a fraction, move from numerator to denominator, then read the whole fraction.
#[test]
fn fraction_navigation() -> Result<()> {
    init_nav("uz", "<math><mfrac id='frac'><mi id='num'>x</mi><mi id='den'>y</mi></mfrac></math>")?;
    set_navigation_node("frac", 0)?;
    assert_move("ZoomIn", "num", &["surat", "iks"])?;
    assert_move("MoveNext", "den", &["maxraj", "igrek"])?;
    assert_move("ZoomOut", "frac", &["kasr", "surat", "maxraj"])?;
    assert_move("ReadCurrent", "frac", &["kasr oxiri"])?;
    return Ok(());
}

/// The math markup keeps the exponent and the radicand separately reachable.
#[test]
fn power_and_root_navigation() -> Result<()> {
    init_nav("uz", "<math><msup id='pow'><mi id='base'>x</mi><msqrt id='root'><mi id='rad'>y</mi></msqrt></msup></math>")?;
    set_navigation_node("pow", 0)?;
    assert_move("ZoomIn", "base", &["asos", "iks"])?;
    assert_move("MoveNext", "root", &["daraja koʻrsatkichi", "kvadrat ildiz"])?;
    assert_move("ZoomIn", "rad", &["ildiz ostidagi ifoda", "igrek"])?;
    return Ok(());
}

/// Move between actual matrix cells with the shared vertical and horizontal commands.
#[test]
fn matrix_navigation() -> Result<()> {
    init_nav("uz", "<math><mrow><mo>[</mo><mtable>
        <mtr><mtd><mn id='a'>1</mn></mtd><mtd><mn id='b'>2</mn></mtd></mtr>
        <mtr><mtd><mn id='c'>3</mn></mtd><mtd><mn id='d'>4</mn></mtd></mtr>
        </mtable><mo>]</mo></mrow></math>")?;
    set_navigation_node("a", 0)?;
    assert_move("MoveCellNext", "b", &["2-ustun", "ikki"])?;
    assert_move("MoveCellDown", "d", &["toʻrt"])?;
    let end = do_navigate_command("MoveCellNext")?;
    assert!(end.contains("keyingi ustun yoʻq"), "{end}");
    return Ok(());
}

/// DescribeCurrent uses the localized structural overview.
#[test]
fn fraction_overview() -> Result<()> {
    init_nav("uz", "<math><mfrac id='frac'><mi>x</mi><mi>y</mi></mfrac></math>")?;
    set_navigation_node("frac", 0)?;
    assert_move("DescribeCurrent", "frac", &["kasr"])?;
    return Ok(());
}

/// A coefficient is read compactly and its implied operator is skipped in navigation.
#[test]
fn implicit_product_navigation() -> Result<()> {
    init_nav("uz", "<math><mrow id='product'><mn id='coefficient'>2</mn>
        <mo id='times'>⁢</mo><msup id='power'><mi>x</mi><mn>3</mn></msup>
        </mrow></math>")?;
    assert_eq!(get_spoken_text()?, "ikki iks kubi");
    set_navigation_node("coefficient", 0)?;
    assert_move("MoveNext", "power", &["iks kubi"])?;
    return Ok(());
}

fn assert_move(command: &str, id: &str, words: &[&str]) -> Result<()> {
    let speech = do_navigate_command(command)?;
    assert_eq!(get_navigation_mathml_id()?.0, id, "{command}: {speech}");
    for word in words {
        assert!(speech.contains(word), "{command}: expected {word:?} in {speech:?}");
    }
    return Ok(());
}

/// Grammatical reordering preserves the visible comparison as its own stop.
#[test]
fn localized_comparison_operator_stop() -> Result<()> {
    init_nav("uz", "<math><mrow id='rel'><mi id='x'>x</mi><mo id='lt'>&lt;</mo><mn id='n'>5</mn></mrow></math>")?;
    set_navigation_node("x", 0)?;
    assert_move("MoveNext", "lt", &["kichik"])?;
    assert_move("MoveNext", "n", &["besh"])?;
    assert_move("MoveNext", "n", &["oʻngga oʻtib boʻlmaydi", "ifoda oxiri"])?;
    assert_move("MoveStart", "x", &["ifoda boshiga", "iks"])?;
    assert_move("MoveEnd", "n", &["ifoda oxiriga", "besh"])?;
    assert_move("WhereAmI", "n", &["ichida", "iks beshdan kichik"])?;
    return Ok(());
}

/// Hearing context while in a denominator identifies its parent fraction.
#[test]
fn compound_denominator_context() -> Result<()> {
    init_nav("uz", "<math><mfrac id='frac'><mn id='num'>1</mn>
        <mrow id='den'><mi>x</mi><mo>+</mo><mn>1</mn></mrow>
        </mfrac></math>")?;
    set_navigation_node("frac", 0)?;
    assert_move("ZoomIn", "num", &["surat ichida", "bir"])?;
    assert_move("MoveNext", "den", &["maxraj ichida", "iks plus bir"])?;
    assert_move("WhereAmI", "den", &["ichida", "kasr oxiri"])?;
    assert_move("ZoomOut", "frac", &["maxraj qismidan chiqildi"])?;
    return Ok(());
}

/// The edge of an exponent has a localized error announcement.
#[test]
fn exponent_edge() -> Result<()> {
    init_nav("uz", "<math><msup id='p'><mi id='base'>x</mi><mn id='exp'>2</mn></msup></math>")?;
    set_navigation_node("p", 0)?;
    assert_move("ZoomIn", "base", &["asos", "iks"])?;
    assert_move("MoveNext", "exp", &["daraja koʻrsatkichi", "ikki"])?;
    assert_move("MoveNext", "exp", &["oʻngga oʻtib boʻlmaydi", "daraja koʻrsatkichi oxiri"])?;
    return Ok(());
}

/// Reading a matrix cell announces both coordinates and the value.
#[test]
fn matrix_cell_position_and_bottom_edge() -> Result<()> {
    init_nav("uz", "<math><mrow><mo>[</mo><mtable>
        <mtr><mtd><mn id='a'>1</mn></mtd></mtr>
        <mtr><mtd><mn id='b'>2</mn></mtd></mtr>
        </mtable><mo>]</mo></mrow></math>")?;
    set_navigation_node("b", 0)?;
    assert_move("ReadCellCurrent", "b", &["2-satr", "1-ustun", "ikki"])?;
    assert_move("MoveCellDown", "b", &["pastdagi katakka oʻtib boʻlmaydi", "keyingi satr yoʻq"])?;
    assert_move("MoveCellUp", "a", &["1-satr", "bir"])?;
    return Ok(());
}

/// Regional Uzbek uses decimal commas and reads the denominator first.
#[test]
fn regional_uzbek_fraction() -> Result<()> {
    use libmathcat::interface::get_preference;

    init_nav("uz-UZ", "<math><mfrac><mn>2</mn><mn>3</mn></mfrac></math>")?;
    assert_eq!(get_preference("DecimalSeparators")?, ",");
    assert_eq!(get_spoken_text()?, "uchdan ikki");
    return Ok(());
}

/// Moving out of a fraction to the last token announces the endpoint in Uzbek.
#[test]
fn move_to_final_token() -> Result<()> {
    init_nav("uz", "<math><mrow>
        <mfrac><mi id='num'>x</mi><mrow><mi>y</mi><mo>+</mo><mn>1</mn></mrow></mfrac>
        <mo>+</mo><mn id='last'>78</mn></mrow></math>")?;
    set_navigation_node("num", 0)?;
    return assert_move("MoveEnd", "last", &["ifoda oxiriga", "yetmish sakkiz"]);
}

/// Reading each cell in column two announces both coordinates and its value.
#[test]
fn second_column_readings() -> Result<()> {
    init_nav("uz", "<math><mo>(</mo><mtable>
        <mtr><mtd><mn>12</mn></mtd><mtd><mn id='top'>34</mn></mtd></mtr>
        <mtr><mtd><mn>56</mn></mtd><mtd><mn id='bottom'>78</mn></mtd></mtr>
        </mtable><mo>)</mo></math>")?;
    set_navigation_node("top", 0)?;
    assert_move("MoveCellDown", "bottom", &["yetmish sakkiz"])?;
    assert_move("ReadCellCurrent", "bottom", &["2-satr", "2-ustun", "yetmish sakkiz"])?;
    assert_move("MoveCellUp", "top", &["oʻttiz toʻrt"])?;
    return assert_move("ReadCellCurrent", "top", &["1-satr", "2-ustun", "oʻttiz toʻrt"]);
}
