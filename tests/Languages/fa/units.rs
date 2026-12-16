//! Persian (fa): Units: SI prefixes and rates.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: SI prefix and unit are joined with ZWNJ and stay singular after a number.
#[test]
fn unit_with_si_prefix() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3</mn>
            <mi intent=":unit">kg</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "3 کیلو‌گرم");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A unit ratio uses 'بر' (per) and the units stay singular.
#[test]
fn unit_rate() -> Result<()> {
    let expr = r#"
        <math>
            <mn>5</mn>
            <mi intent=":unit">m</mi>
            <mo>/</mo>
            <mi intent=":unit">s</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "5, متر بر ثانیه");
}

#[test]
fn unicode_unit_pronunciation() -> Result<()> {
    for (expr, plain, spoken) in [
        ("<math><mi>㎏</mi></math>", "کیلوگرم", "کیلوگِرَم"),
        ("<math><mi>㎎</mi></math>", "میلی‌گرم", "می‌لی‌گِرَم"),
        ("<math><mi>㎟</mi></math>", "میلی‌متر مربع", "می‌لی‌مترِ مربع"),
    ] {
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test_prefs("fa", style, vec![("TTS", "None")], expr, plain)?;
            test_prefs("fa", style, vec![("TTS", "SSML")], expr, spoken)?;
        }
    }
    return Ok(());
}

#[test]
fn metric_powers_across_encodings() -> Result<()> {
    for (symbol, power, suffix, plain, ssml) in [
        ("m", "2", "²", "متر مربع", "متر مربع"),
        ("cm", "3", "³", "سانتی‌متر مکعب", "سانتی‌متر مکعب"),
        ("mm", "2", "²", "میلی‌متر مربع", "می‌لی‌مترِ مربع"),
    ] {
        for expr in [
            format!("<math><mtext>{symbol}{suffix}</mtext></math>"),
            format!("<math><msup><mtext>{symbol}</mtext><mn>{power}</mn></msup></math>"),
            format!(r#"<math><msup><mi intent=":unit">{symbol}</mi><mn>{power}</mn></msup></math>"#),
        ] {
            for style in ["SimpleSpeak", "ClearSpeak"] {
                for (tts, expected) in [("None", plain), ("SSML", ssml)] {
                    for verbosity in ["Medium", "Terse"] {
                        let speech = if symbol == "m" && verbosity == "Terse" { "اِم مربع" } else { expected };
                        test_prefs("fa", style, vec![("TTS", tts), ("Verbosity", verbosity)], &expr, speech)?;
                    }
                }
            }
        }
    }
    return Ok(());
}

#[test]
fn measured_numbers_and_unit_pronunciation() -> Result<()> {
    for (expr, plain, ssml) in [
        (r#"<math><mn>2.5</mn><mi intent=":unit">mm</mi></math>"#, "2.5 میلی‌متر", "2.5 می‌لی‌متر"),
        (r#"<math><mn>3</mn><mi intent=":unit">g</mi></math>"#, "3 گرم", "3 گِرَم"),
        (r#"<math><mi intent=":unit">mg</mi></math>"#, "میلی‌گرم", "می‌لی‌گِرَم"),
    ] {
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test_prefs("fa", style, vec![("TTS", "None")], expr, plain)?;
            test_prefs("fa", style, vec![("TTS", "SSML")], expr, ssml)?;
        }
    }
    return Ok(());
}
