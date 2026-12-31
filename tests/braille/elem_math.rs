use anyhow::Result;
use crate::common::{abs_rules_dir_path, test_braille, test_braille_prefs};
use libmathcat::interface::{errors_to_string, get_braille, get_supported_braille_codes, set_mathml, set_preference, set_rules_dir};

#[test]
fn mlongdiv_unsupported_latex_en() -> Result<()> {
    let expr = "<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>";
    test_braille("LaTeX", expr, "Long\\space division\\space encountered\\space but\\space not\\space supported")?;
    return Ok(());
}

#[test]
fn mstack_unsupported_latex_en() -> Result<()> {
    let expr = "<math><mstack><mn>123</mn><msrow><mo>+</mo><mn>456</mn></msrow><msline/></mstack></math>";
    test_braille("LaTeX", expr, "Elementary\\space math\\space encountered\\space but\\space not\\space supported")?;
    return Ok(());
}

#[test]
fn mlongdiv_unsupported_swedish() -> Result<()> {
    let expr = "<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>";
    test_braille_prefs(
        "Swedish",
        vec![("Language", "sv")],
        expr,
        "⠠⠙⠊⠧⠊⠎⠊⠕⠝⠎⠥⠏⠏⠎⠞⠜⠇⠇⠝⠊⠝⠛⠀⠥⠏⠏⠞⠜⠉⠅⠞⠀⠍⠑⠝⠀⠎⠞⠪⠙⠎⠀⠊⠝⠞⠑",
    )?;
    return Ok(());
}

/// All codes include the shared rules for a spatial mstack, but only Nemeth and UEB define the variables that they use.
/// In the other codes, an element without a rule that comes before the shared rules (e.g., an mglyph) was an error.
#[test]
fn shared_mstack_rules_in_all_codes() -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    for code in get_supported_braille_codes()? {
        set_preference("BrailleCode", &code)?;
        for element in ["<mglyph src='a.png' alt='a'/>", "<none/>", "<menclose notation='madruwb'><mi>x</mi></menclose>"] {
            set_mathml(format!("<math><mi>y</mi><mo>=</mo>{element}</math>"))?;
            if let Err(e) = get_braille("") {
                panic!("code={code}, element={element}: {}", errors_to_string(&e));
            }
        }
    }
    return Ok(());
}
