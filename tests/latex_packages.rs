//! Speech for the LaTeX of packages that only the LaTeX parser reads: siunitx (numbers, units, and quantities) and
//! mhchem (`\ce`, chemical formulas and equations). The parser's MathML is checked in `src/parser/latex/siunitx.rs`
//! and `src/parser/latex/mhchem.rs`. These tests check that speech knows the units are units, which it learns from
//! `intent=":unit"`, and that a `\ce` is chemistry, which it learns from `intent=":chemical-equation"`.

#![allow(clippy::needless_return)]

mod common;

use anyhow::Result;
use common::*;

/// The MathML that the LaTeX parser makes from `latex`, with the `LaTeX_PerMode` preference `per`
fn mathml_of(latex: &str, per: &str) -> String {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_preference("LaTeX_PerMode", per).unwrap();
    let mathml = libmathcat::parser::Braille_to_MathML(latex, "LaTeX").unwrap_or_else(|e| panic!("{latex}: {e}"));
    set_preference("LaTeX_PerMode", "NegativeExponent").unwrap();
    return mathml;
}

/// Check the speech of `latex` in SimpleSpeak and ClearSpeak
fn check(latex: &str, per: &str, simple_speak: &str, clear_speak: &str) -> Result<()> {
    let mathml = mathml_of(latex, per);
    test("en", "SimpleSpeak", &mathml, simple_speak)?;
    test("en", "ClearSpeak", &mathml, clear_speak)?;
    return Ok(());
}

/// A unit after a number is singular for 1 and plural otherwise, and its prefix is spoken
#[test]
fn quantity_with_prefix() -> Result<()> {
    check(r"\qty{1}{\kilo\gram}", "NegativeExponent", "1 kilo-gram", "1 kilo-gram")?;
    check(r"\qty{5}{\kilo\gram}", "NegativeExponent", "5 kilo-grams", "5 kilo-grams")?;
    check(r"\SI{10}{\kHz}", "NegativeExponent", "10 kilo-hertz", "10 kilo-hertz")?;
    check(r"\qty{3}{\milli\litre}", "NegativeExponent", "3 milli-litres", "3 milli-litres")?;
    return Ok(());
}

/// `\per` with the default preference is a negative power, which is spoken "per"; the unit before it is plural
#[test]
fn per_as_negative_exponent() -> Result<()> {
    check(r"\qty{3}{\metre\per\second}", "NegativeExponent", "3 metres per second", "3 metres per second")?;
    check(r"\qty{1}{\metre\per\second}", "NegativeExponent", "1 metre per second", "1 metre per second")?;
    check(
        r"\qty{3}{\metre\per\second\squared}",
        "NegativeExponent",
        "3, metres per second squared",
        "3, metres per second squared",
    )?;
    check(
        r"\qty{3}{\joule\per\mole\per\kelvin}",
        "NegativeExponent",
        "3, joules per mole per kelvin",
        "3, joules per mole per kelvin",
    )?;
    return Ok(());
}

/// A quantity with an uncertainty is in parentheses, and the unit after them is not multiplied ("times");
/// a compact uncertainty such as 1.23(4) is spoken as ±
#[test]
fn uncertainty() -> Result<()> {
    check(
        r"\qty{1.2 \pm 0.1}{\metre}",
        "NegativeExponent",
        "open paren, 1.2 plus or minus 0.1, close paren; metres",
        "open paren, 1.2 plus or minus 0.1, close paren; metres",
    )?;
    check(
        r"\qty{1.23(4)}{\metre}",
        "NegativeExponent",
        "open paren, 1.23 plus or minus 0.04, close paren; metres",
        "open paren, 1.23 plus or minus 0.04, close paren; metres",
    )?;
    return Ok(());
}

/// `\per` with the Slash preference is "per"
#[test]
fn per_as_slash() -> Result<()> {
    check(r"\qty{3}{\metre\per\second}", "Slash", "3 metres per second", "3 metres per second")?;
    check(
        r"\qty{9.8}{\metre\per\second\squared}",
        "Slash",
        "9.8, metres per second squared",
        "9.8, metres per second squared",
    )?;
    // More than one unit after the slash are in parentheses, which are not spoken
    check(
        r"\qty{4.2}{\joule\per\kilogram\per\kelvin}",
        "Slash",
        "4.2; joules per, kilo-gram kelvins",
        "4.2; joules per, kilo-gram kelvins",
    )?;
    return Ok(());
}

/// `\per` with the Fraction preference is "per" too
#[test]
fn per_as_fraction() -> Result<()> {
    check(r"\qty{3}{\metre\per\second}", "Fraction", "3 metres per second", "3 metres per second")?;
    check(
        r"\qty{4.2}{\joule\per\kilogram\per\kelvin}",
        "Fraction",
        "4.2, joules per kilo-gram kelvin",
        "4.2, joules per kilo-gram kelvin",
    )?;
    return Ok(());
}

/// Units typed as they print, with `.`, `/`, and `^`
#[test]
fn literal_units() -> Result<()> {
    check(
        r"\si{kg.m/s^2}",
        "NegativeExponent",
        "kilo-gram, metres per second squared",
        "kilo-gram, metres per second squared",
    )?;
    return Ok(());
}

/// Degrees, degrees Celsius, and percent
#[test]
fn degrees_and_percent() -> Result<()> {
    check(r"\qty{30}{\degree}", "NegativeExponent", "30 degrees", "30 degrees")?;
    check(r"\qty{25}{\degreeCelsius}", "NegativeExponent", "25 degrees celsius", "25 degrees celsius")?;
    check(r"\qty{5}{\percent}", "NegativeExponent", "5 percent", "5 percent")?;
    check(r"\ang{1;2;3}", "NegativeExponent", "1 degree 2 minutes 3 seconds", "1 degree 2 minutes 3 seconds")?;
    return Ok(());
}

/// A power of ten in a number
#[test]
fn exponents() -> Result<()> {
    check(
        r"\num{1.2e-3}",
        "NegativeExponent",
        "1.2 times 10 to the negative 3",
        "1.2 times 10 to the negative 3 power",
    )?;
    check(
        r"\qty{1.2e3}{\newton\metre}",
        "NegativeExponent",
        "1.2 times 10 cubed, newton metres",
        "1.2 times 10 cubed, newton metres",
    )?;
    return Ok(());
}

/// Units that do not take a prefix: knots and millimetres of mercury
#[test]
fn units_without_prefixes() -> Result<()> {
    check(r"\qty{12}{\knot}", "NegativeExponent", "12 knots", "12 knots")?;
    check(r"\qty{1}{\knot}", "NegativeExponent", "1 knot", "1 knot")?;
    check(r"\qty{760}{\mmHg}", "NegativeExponent", "760 millimetres of mercury", "760 millimetres of mercury")?;
    return Ok(());
}

/// Ranges repeat the unit
#[test]
fn ranges() -> Result<()> {
    check(r"\qtyrange{1}{2}{\metre}", "NegativeExponent", "1 metre, to 2 metres", "1 metre, to 2 metres")?;
    return Ok(());
}

/// Check the speech of `\ce{ce}` with `style` and the verbosity `verbosity`
fn check_ce(ce: &str, style: &str, verbosity: &str, speech: &str) -> Result<()> {
    let mathml = mathml_of(&format!("\\ce{{{ce}}}"), "NegativeExponent");
    test_prefs("en", style, vec![("Verbosity", verbosity)], &mathml, speech)?;
    return Ok(());
}

/// Formulas. The speech of all but H₂O is the same as that of the MathML MathJax makes from them, in
/// `tests/Languages/en/chemistry.rs` (which for H₂O is an `msub`, not mhchem's MathML)
#[test]
fn ce_formulas() -> Result<()> {
    check_ce("H2O", "ClearSpeak", "Terse", "cap h, 2, cap o")?;
    check_ce("H2O", "ClearSpeak", "Medium", "cap h, sub 2; cap o")?;
    check_ce("SO4^2+", "SimpleSpeak", "Terse", "cap s; cap o, 4, 2 plus")?;
    check_ce("SO4^2+", "SimpleSpeak", "Medium", "cap s; cap o, sub 4, super 2 plus")?;
    check_ce("Fe^{II}Fe^{III}O4", "SimpleSpeak", "Terse", "cap f e, 2; cap f e, 3; cap o, 4")?;
    // an oxidation state and then a subscript are two pairs of scripts; the roman numeral is still a number
    check_ce("Fe^{III}_2O3", "SimpleSpeak", "Medium", "cap f e, super 3; sub 2; cap o, sub 3")?;
    check_ce("NaCl(aq)", "ClearSpeak", "Medium", "cap n eigh, cap c l, aqueous")?;
    check_ce(
        "[Cu(NH3)4]^2+",
        "ClearSpeak",
        "Medium",
        "open bracket; cap c u; open paren, cap n, cap h, sub 3; close paren sub 4; close bracket super 2 plus",
    )?;
    check_ce("CH3-CH=CH2", "ClearSpeak", "Medium", "cap c, cap h, sub 3; single bond cap c, cap h, double bond cap c, cap h, sub 2")?;
    return Ok(());
}

/// Equations: reactions, states of aggregation, equilibria, and scripts before an element. The first two are the same
/// as the speech of MathJax's MathML. That of the equilibrium has its pauses in other places, because MathJax's arrow
/// is two harpoons in an `mover`, and here it is ⇌.
#[test]
fn ce_equations() -> Result<()> {
    check_ce(
        "^{14}_{6}C -> ^{14}_{7}N + ^{0}_{-1}e",
        "ClearSpeak",
        "Medium",
        "super 14, sub 6, cap c; reacts to form; super 14, sub 7, cap n; plus super 0, sub negative 1, e",
    )?;
    check_ce(
        "2HCl(aq) + 2Na(s) -> 2NaCl(aq) + H2(g)",
        "SimpleSpeak",
        "Terse",
        "2, cap h, cap c l, aqueous; plus, 2, cap n eigh, solid; forms; 2, cap n eigh, cap c l, aqueous; plus, cap h, 2, gas",
    )?;
    check_ce(
        "H2(g) + I2(g) <=> 2HI(g)",
        "SimpleSpeak",
        "Terse",
        "cap h, 2, gas; plus, cap i, 2, gas; is in equilibrium with; 2, cap h, cap i, gas",
    )?;
    check_ce("H2 <=>> 2H", "ClearSpeak", "Medium", "cap h, sub 2; is in equilibrium biased to the right with; 2 cap h")?;
    check_ce(
        "Ag+ + Cl- -> AgCl v",
        "ClearSpeak",
        "Medium",
        "cap eigh g, super plus; plus cap c l, super minus; reacts to form, cap eigh g, cap c l; down arrow",
    )?;
    return Ok(());
}

/// Text over an arrow
#[test]
fn ce_arrow_with_text() -> Result<()> {
    check_ce("A + B ->[\\text{heat}] C", "ClearSpeak", "Medium", "cap eigh plus cap b; reacts to form with heat above, cap c")?;
    return Ok(());
}

/// Check the speech of `\pu{pu}` in SimpleSpeak and ClearSpeak
fn check_pu(pu: &str, simple_speak: &str, clear_speak: &str) -> Result<()> {
    return check(&format!("\\pu{{{pu}}}"), "NegativeExponent", simple_speak, clear_speak);
}

/// The units of `\pu` are units for speech, with their prefixes and powers
#[test]
fn pu_units() -> Result<()> {
    check_pu("123 kJ", "123 kilo-joules", "123 kilo-joules")?;
    check_pu("1 mol", "1 mole", "1 mole")?;
    check_pu("25 °C", "25 degrees celsius", "25 degrees celsius")?;
    check_pu("2 \\mu m", "2 micro-metres", "2 micro-metres")?;
    check_pu("3 m^{2}", "3 metres squared", "3 metres squared")?;
    check_pu("5 %", "5 percent", "5 percent")?;
    check_pu("J*s", "joule seconds", "joule seconds")?;
    return Ok(());
}

/// A `/` is "per", and `//` is a fraction
#[test]
fn pu_per() -> Result<()> {
    check_pu("2.5 mmol/L", "2.5, milli-moles, per litre", "2.5, milli-moles, per litre")?;
    check_pu("123 kJ//mol", "123 kilo-joules per mole", "123 kilo-joules per mole")?;
    check_pu("1.2x10^3 m/s^2", "1.2 times 10 cubed, metres per second squared", "1.2 times 10 cubed, metres per second squared")?;
    return Ok(());
}

/// The LaTeX braille of a `\ce` is a `\ce`, so it reads back as chemistry; scripts in an `mmultiscripts` keep their
/// `_` and `^`, also when they are one character
#[test]
fn ce_to_latex_braille() -> Result<()> {
    test_braille("LaTeX", &mathml_of(r"\ce{H2O}", "NegativeExponent"), r"\ce{H_2 O}")?;
    test_braille("LaTeX", &mathml_of(r"\ce{Na+}", "NegativeExponent"), r"\ce{Na^+}")?;
    test_braille("LaTeX", &mathml_of(r"\ce{^{227}_{90}Th+}", "NegativeExponent"), r"\ce{_{90}^{227}Th^+}")?;
    test_braille("LaTeX", &mathml_of(r"\ce{2H2 + O2 -> 2H2O}", "NegativeExponent"), r"\ce{2H_2 + O_2 -> 2H_2 O}")?;
    test_braille("LaTeX", &mathml_of(r"\ce{A <=>> B}", "NegativeExponent"), r"\ce{A <=>> B}")?;
    test_braille("LaTeX", &mathml_of(r"\ce{A ->[H2O][heat] B}", "NegativeExponent"), r"\ce{A ->[H_2 O][heat] B}")?;
    test_braille("LaTeX", &mathml_of(r"x + \ce{O2}", "NegativeExponent"), r"x + \ce{O_2}")?;
    return Ok(());
}

/// The LaTeX braille of a unit is a `\unit`, and of a number and its unit a `\qty`, with the units as they print
#[test]
fn units_to_latex_braille() -> Result<()> {
    test_braille("LaTeX", &mathml_of(r"\qty{3}{\metre\per\second}", "NegativeExponent"), r"\qty{3}{m.s^{-1}}")?;
    test_braille("LaTeX", &mathml_of(r"\unit{\metre\squared}", "NegativeExponent"), r"\unit{m^2}")?;
    test_braille("LaTeX", &mathml_of(r"\qty{1.2e-3}{\newton\metre}", "NegativeExponent"), r"\qty{1.2e-3}{N.m}")?;
    test_braille("LaTeX", &mathml_of(r"\qty{1.2 \pm 0.1}{\metre}", "NegativeExponent"), r"\qty{1.2 \pm 0.1}{m}")?;
    test_braille("LaTeX", &mathml_of(r"\qty{3}{\micro\metre}", "NegativeExponent"), r"\qty{3}{\mathrm{\mu}m}")?;
    test_braille("LaTeX", &mathml_of(r"\qtyrange{1}{2}{\metre}", "NegativeExponent"), r"\qty{1}{m} \text{to} \qty{2}{m}")?;
    return Ok(());
}

/// The LaTeX braille of chemistry and units reads back as the same math, with the same intents
#[test]
fn latex_braille_round_trips() -> Result<()> {
    let cases = [
        r"\ce{H2O}", r"\ce{Fe^{III}_2O3}", r"\ce{SO4^2-}", r"\ce{2H2 + O2 -> 2H2O}", r"\ce{A <=> B}", r"\ce{A <=>> B}",
        r"\ce{A <<=> B}", r"\ce{A <--> B}", r"\ce{A ->[H2O][heat] B}", r"\ce{A ->[H2O] B}", r"\ce{NaCl(aq)}",
        r"\ce{^{14}_{6}C}", r"\ce{CH3-CH=CH2}", r"\ce{CO2 ^}", r"\ce{[Cu(NH3)4]^2+}", r"x + \ce{O2}",
        r"\qty{3}{\metre\per\second}", r"\qty{5}{\kilo\gram}", r"\unit{\metre\squared}", r"\qty{25}{\degreeCelsius}",
        r"\qty{1.2e3}{\newton\metre}", r"\qty{1.2e-3}{\metre}", r"\pu{2.5 mmol/L}", r"x + \qty{2}{\metre}", r"\qty{3}{\ohm}",
        r"\qty{3}{\micro\metre}", r"\qty{1.2 \pm 0.1}{\metre}", r"\qtyrange{1}{2}{\metre}", r"\SI{3}{m/s}",
    ];
    for latex in cases {
        let mathml = mathml_of(latex, "NegativeExponent");
        set_preference("BrailleCode", "LaTeX").unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();
        let written = canonical(&mathml);
        let braille = libmathcat::get_braille("").unwrap();
        let read_back = mathml_of(&braille, "NegativeExponent");
        assert_eq!(canonical(&read_back), written, "{latex} was written as {braille}");
    }
    return Ok(());
}

/// The canonical MathML of `mathml`, without its ids (which are made up each time)
fn canonical(mathml: &str) -> String {
    libmathcat::set_mathml(mathml).unwrap();
    let canonical = libmathcat::interface::get_navigation_mathml().unwrap().0;
    return regex::Regex::new(r" (id|data-id-added)='[^']*'").unwrap().replace_all(&canonical, "").to_string();
}

/// Slashes after the first in a `\pu` are read one after the other, not each inside the last
#[test]
fn pu_slashes() -> Result<()> {
    let a = mathml_of(r"\pu{1 J/mol/K}", "NegativeExponent");
    assert_eq!(
        a,
        r#"<math><mrow><mn>1</mn><mrow intent=":unit"><mi mathvariant="normal">J</mi><mo>/</mo><mi mathvariant="normal">mol</mi><mo>/</mo><mi mathvariant="normal">K</mi></mrow></mrow></math>"#
    );
    let b = mathml_of(r"\pu{1 J//mol/K}", "NegativeExponent");
    assert!(b.contains(r#"<mfrac intent=":unit"><mi mathvariant="normal">J</mi><mrow><mi mathvariant="normal">mol</mi><mo>/</mo><mi mathvariant="normal">K</mi></mrow></mfrac>"#), "{b}");
    return Ok(());
}

