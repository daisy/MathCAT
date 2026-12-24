//! Source: A. G. Bykov (editor), Russian notation for mathematics and natural sciences, 2009.
//! Expectations come from the supplied transcription, not from MathCAT's generated output.

use crate::common::*;
use anyhow::Result;

#[test]
fn digit_groups() -> Result<()> {
    // Section 2, example 1: point 3 separates the three-digit classes of twenty million.
    return test_braille("Russian", "<math><mn>20000000</mn></math>", "⠼⠃⠚⠄⠚⠚⠚⠄⠚⠚⠚");
}

#[test]
fn roman_number() -> Result<()> {
    // Section 2, rule 3 and example 5: one capital Latin indicator for all of MDC (1600).
    return test_braille("Russian", "<math><mn mathvariant='normal'>MDC</mn></math>", "⠨⠍⠙⠉");
}

#[test]
fn binary_plus_minus() -> Result<()> {
    // Section 3, rule 1: an arithmetic plus-or-minus has a preceding blank.
    test_braille("Russian", "<math><mn>3</mn><mo>±</mo><mn>2</mn></math>", "⠼⠉⠀⠖⠤⠼⠃")?;
    return test_braille("Russian", "<math><mi>x</mi><mo>±</mo><mi>y</mi></math>", "⠠⠭⠀⠖⠤⠽");
}

#[test]
fn unary_plus_minus() -> Result<()> {
    // Section 3, rule 1 and example 2: a sign on an operand has no preceding blank.
    test_braille("Russian", "<math><mo>±</mo><mi>x</mi></math>", "⠖⠤⠠⠭")?;
    return test_braille("Russian", "<math><mo>(</mo><mo>±</mo><mn>1</mn><mo>)</mo></math>", "⠣⠖⠤⠼⠁⠜");
}

#[test]
fn binary_minus_plus() -> Result<()> {
    // Section 3, rule 1 applies to minus-or-plus as well as plus-or-minus.
    return test_braille("Russian", "<math><mi>x</mi><mo>∓</mo><mi>y</mi></math>", "⠠⠭⠀⠤⠖⠽");
}

#[test]
fn unary_minus_plus() -> Result<()> {
    // Section 3, rule 1: negating the choice of sign does not turn a prefix sign into an operation.
    return test_braille("Russian", "<math><mo>(</mo><mo>∓</mo><mn>1</mn><mo>)</mo></math>", "⠣⠤⠖⠼⠁⠜");
}

#[test]
fn modulo_followed_by_letter() -> Result<()> {
    // Use the reviewer-confirmed abbreviation for mod; section 4, rule 7 renews the letter indicator.
    test_braille("Russian", "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>", "⠠⠁⠫⠍⠠⠝")?;
    test_braille("Russian", "<math><mi>a</mi><mi>mod</mi><mi>n</mi></math>", "⠠⠁⠫⠍⠠⠝")?;
    return test_braille("Russian", "<math><mi>a</mi><mtext>mod</mtext><mi>n</mi></math>", "⠠⠁⠫⠍⠠⠝");
}

#[test]
fn modulo_followed_by_number() -> Result<()> {
    // Section 4, rule 7: a number after a keyed term must retain its own number indicator.
    return test_braille("Russian", "<math><mn>10</mn><mo>mod</mo><mn>3</mn><mo>=</mo><mn>1</mn></math>",
        "⠼⠁⠚⠫⠍⠼⠉⠀⠶⠼⠁");
}

#[test]
fn modulo_in_congruence() -> Result<()> {
    // Apply section 4's key rules inside the conventional parenthesized modulus notation.
    test_braille("Russian", "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>",
        "⠼⠁⠚⠀⠰⠶⠼⠁⠣⠫⠍⠠⠝⠜")?;
    return test_braille("Russian", "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mn>3</mn><mo>)</mo></math>",
        "⠼⠁⠚⠀⠰⠶⠼⠁⠣⠫⠍⠼⠉⠜");
}

#[test]
fn bold_modulo() -> Result<()> {
    // Section 4, rule 6: an upright bold term uses key 12456 instead of the light key 1246.
    return test_braille("Russian", "<math><mi mathvariant='bold'>mod</mi><mi>n</mi></math>", "⠻⠍⠠⠝");
}

#[test]
fn degree_attaches_to_number() -> Result<()> {
    // Section 5, rule 2 and example 1: no blank before the degree sign.
    return test_braille("Russian", "<math><mn>10</mn><mo>°</mo></math>", "⠼⠁⠚⠨⠴");
}

#[test]
fn parentheses() -> Result<()> {
    // Section 6, round-bracket table: the grouped sum uses 126 and 345.
    return test_braille("Russian", "<math><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo>)</mo></math>", "⠣⠠⠁⠀⠖⠃⠜");
}

#[test]
fn modulus() -> Result<()> {
    // Section 7's available table: dots 456 open and close absolute value.
    return test_braille("Russian", "<math><mo>|</mo><mi>x</mi><mo>|</mo></math>", "⠸⠠⠭⠸");
}

#[test]
fn inclined_fraction_bar() -> Result<()> {
    // Section 8's table gives dots 6|34 for the inclined fraction bar.
    return test_braille("Russian", "<math><mn>2</mn><mo>/</mo><mn>3</mn></math>", "⠼⠃⠠⠌⠼⠉");
}

#[test]
fn powers() -> Result<()> {
    // Section 9, rules 1 and 3: symbolic powers close with 156; integer powers use lowered digits.
    test_braille("Russian", "<math><msup><mi>x</mi><mi>n</mi></msup></math>", "⠠⠭⠌⠝⠱")?;
    return test_braille("Russian", "<math><msup><mi>x</mi><mn>7</mn></msup></math>", "⠠⠭⠌⠶");
}

#[test]
fn square_root() -> Result<()> {
    // Section 9, rule 8: keep the degree terminator even when the square-root degree is omitted.
    return test_braille("Russian", "<math><msqrt><mi>x</mi></msqrt></math>", "⠩⠱⠠⠭⠹");
}

#[test]
fn multiplication_after_root() -> Result<()> {
    // Section 9, rule 9: multiplication after a root always has a visible multiplication sign.
    test_braille("Russian", "<math><msqrt><mi>x</mi></msqrt><mi>y</mi></math>", "⠩⠱⠠⠭⠹⠄⠽")?;
    // Section 9, example 15: the same requirement holds after a root of degree six.
    test_braille("Russian", "<math><mroot><mi>x</mi><mn>6</mn></mroot><msqrt><mi>y</mi></msqrt></math>",
        "⠩⠖⠱⠠⠭⠹⠄⠩⠱⠽⠹")?;
    // Addition after a root is not multiplication and must not acquire a dot.
    return test_braille("Russian", "<math><msqrt><mi>x</mi></msqrt><mo>+</mo><mi>y</mi></math>",
        "⠩⠱⠠⠭⠹⠀⠖⠽");
}

#[test]
fn end_of_proof() -> Result<()> {
    // Section 1, rule 11: the internal full cell in 456|123456|135 belongs to the symbol.
    return test_braille("Russian", "<math><mo>∎</mo></math>", "⠸⠿⠕");
}
