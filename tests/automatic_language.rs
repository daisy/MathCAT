#![allow(clippy::needless_return)]

mod common;
use anyhow::Result;
use common::init_nav;

/// Changing the style after automatic language detection must keep speech and separators in French.
#[test]
fn automatic_french_survives_style_change() -> Result<()> {
    use libmathcat::interface::{get_preference, get_spoken_text, set_mathml, set_preference};
    let mathml = "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
    init_nav("en", mathml)?;
    set_preference("DecimalSeparator", "Auto")?;
    set_preference("Language", "Auto")?;
    set_preference("LanguageAuto", "fr-FR")?;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        set_preference("SpeechStyle", style)?;
        set_mathml(mathml)?;
        anyhow::ensure!(get_spoken_text()?.contains("demi"), "Unexpected automatic {style} speech");
        assert_eq!(get_preference("DecimalSeparators")?, ",");
    }
    set_preference("DecimalSeparator", ".")?;
    set_preference("LanguageAuto", "en")?;
    set_preference("LanguageAuto", "fr-FR")?;
    assert_eq!(get_preference("DecimalSeparators")?, ".");
    return Ok(());
}
