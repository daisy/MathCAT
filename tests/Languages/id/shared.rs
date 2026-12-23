/// Tests for rules shared between speech styles
use crate::common::*;
use anyhow::Result;

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("id", "ClearSpeak", expr, "5 x tambah 1, kongruen dengan 13, modulo 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("id", "ClearSpeak", not_congruent, "q tidak kongruen dengan 1, modulo p")?;
  return Ok(());
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    // NEEDS VERIFICATION by an Indonesian speaker
    test("id", "ClearSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "x bar")?;
    // NEEDS VERIFICATION by an Indonesian speaker
    test("id", "ClearSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "diubah 3 perdua dengan garis di bawah")?;
    // NEEDS VERIFICATION by an Indonesian speaker
    test("id", "ClearSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "diubah dengan 3 perdua; di bawah garis dan di atas garis")?;
    return Ok(());
}
