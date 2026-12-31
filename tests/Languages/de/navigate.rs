//! German navigation speech for a mixed number that contains 1/2.

use crate::common::*;
use anyhow::Result;

/// 3 1/2 is read "3 einhalb" as a whole, without speaking the fraction by itself.
/// Reading only the fraction still says "ein halb", and the whole number still says "3".
#[test]
fn read_half_in_mixed_number() -> Result<()> {
    let mathml = "<math id='math'><mrow id='mixed'><mn id='whole'>3</mn><mo id='plus'>&#x2064;</mo>
            <mfrac id='half'><mn id='num'>1</mn><mn id='denom'>2</mn></mfrac></mrow></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("de", mathml)?;
        set_preference("SpeechStyle", style)?;
        for (id, expected) in [
            ("mixed", "aktuelles lesen; 3 einhalb"),
            ("whole", "aktuelles lesen; 3"),
            ("half", "aktuelles lesen; ein halb"),
        ] {
            set_navigation_node(id, 0)?;
            let speech = do_navigate_command("ReadCurrent")?;
            assert_eq!(speech.trim_end_matches([' ', ',', ';']), expected, "{style}, {id}");
        }
    }
    return Ok(());
}
