//! Speech names for distinct mathematical letter symbols. Wording awaits linguistic review.

use anyhow::Result;
use crate::common::test;

/// Capital and lowercase mathematical a are distinguishable.
#[test]
fn latin_a() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>a</mi></math>", "a")?;
    return test("uz", "SimpleSpeak", "<math><mi>A</mi></math>", "bosh harf a");
}

/// Capital and lowercase mathematical b are distinguishable.
#[test]
fn latin_b() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>b</mi></math>", "be")?;
    return test("uz", "SimpleSpeak", "<math><mi>B</mi></math>", "bosh harf be");
}

/// Capital and lowercase mathematical c are distinguishable.
#[test]
fn latin_c() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>c</mi></math>", "se")?;
    return test("uz", "SimpleSpeak", "<math><mi>C</mi></math>", "bosh harf se");
}

/// Capital and lowercase mathematical d are distinguishable.
#[test]
fn latin_d() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>d</mi></math>", "de")?;
    return test("uz", "SimpleSpeak", "<math><mi>D</mi></math>", "bosh harf de");
}

/// Capital and lowercase mathematical e are distinguishable.
#[test]
fn latin_e() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>e</mi></math>", "e")?;
    return test("uz", "SimpleSpeak", "<math><mi>E</mi></math>", "bosh harf e");
}

/// Capital and lowercase mathematical f are distinguishable.
#[test]
fn latin_f() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>f</mi></math>", "ef")?;
    return test("uz", "SimpleSpeak", "<math><mi>F</mi></math>", "bosh harf ef");
}

/// Capital and lowercase mathematical g are distinguishable.
#[test]
fn latin_g() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>g</mi></math>", "ge")?;
    return test("uz", "SimpleSpeak", "<math><mi>G</mi></math>", "bosh harf ge");
}

/// Capital and lowercase mathematical h are distinguishable.
#[test]
fn latin_h() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>h</mi></math>", "ash")?;
    return test("uz", "SimpleSpeak", "<math><mi>H</mi></math>", "bosh harf ash");
}

/// Capital and lowercase mathematical i are distinguishable.
#[test]
fn latin_i() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>i</mi></math>", "i")?;
    return test("uz", "SimpleSpeak", "<math><mi>I</mi></math>", "bosh harf i");
}

/// Capital and lowercase mathematical j are distinguishable.
#[test]
fn latin_j() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>j</mi></math>", "je")?;
    return test("uz", "SimpleSpeak", "<math><mi>J</mi></math>", "bosh harf je");
}

/// Capital and lowercase mathematical k are distinguishable.
#[test]
fn latin_k() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>k</mi></math>", "ka")?;
    return test("uz", "SimpleSpeak", "<math><mi>K</mi></math>", "bosh harf ka");
}

/// Capital and lowercase mathematical l are distinguishable.
#[test]
fn latin_l() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>l</mi></math>", "el")?;
    return test("uz", "SimpleSpeak", "<math><mi>L</mi></math>", "bosh harf el");
}

/// Capital and lowercase mathematical m are distinguishable.
#[test]
fn latin_m() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>m</mi></math>", "em")?;
    return test("uz", "SimpleSpeak", "<math><mi>M</mi></math>", "bosh harf em");
}

/// Capital and lowercase mathematical n are distinguishable.
#[test]
fn latin_n() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>n</mi></math>", "en")?;
    return test("uz", "SimpleSpeak", "<math><mi>N</mi></math>", "bosh harf en");
}

/// Capital and lowercase mathematical o are distinguishable.
#[test]
fn latin_o() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>o</mi></math>", "o")?;
    return test("uz", "SimpleSpeak", "<math><mi>O</mi></math>", "bosh harf o");
}

/// Capital and lowercase mathematical p are distinguishable.
#[test]
fn latin_p() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>p</mi></math>", "pe")?;
    return test("uz", "SimpleSpeak", "<math><mi>P</mi></math>", "bosh harf pe");
}

/// Capital and lowercase mathematical q are distinguishable.
#[test]
fn latin_q() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>q</mi></math>", "qu")?;
    return test("uz", "SimpleSpeak", "<math><mi>Q</mi></math>", "bosh harf qu");
}

/// Capital and lowercase mathematical r are distinguishable.
#[test]
fn latin_r() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>r</mi></math>", "er")?;
    return test("uz", "SimpleSpeak", "<math><mi>R</mi></math>", "bosh harf er");
}

/// Capital and lowercase mathematical s are distinguishable.
#[test]
fn latin_s() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>s</mi></math>", "es")?;
    return test("uz", "SimpleSpeak", "<math><mi>S</mi></math>", "bosh harf es");
}

/// Capital and lowercase mathematical t are distinguishable.
#[test]
fn latin_t() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>t</mi></math>", "te")?;
    return test("uz", "SimpleSpeak", "<math><mi>T</mi></math>", "bosh harf te");
}

/// Capital and lowercase mathematical u are distinguishable.
#[test]
fn latin_u() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>u</mi></math>", "u")?;
    return test("uz", "SimpleSpeak", "<math><mi>U</mi></math>", "bosh harf u");
}

/// Capital and lowercase mathematical v are distinguishable.
#[test]
fn latin_v() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>v</mi></math>", "ve")?;
    return test("uz", "SimpleSpeak", "<math><mi>V</mi></math>", "bosh harf ve");
}

/// Capital and lowercase mathematical w are distinguishable.
#[test]
fn latin_w() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>w</mi></math>", "dubl ve")?;
    return test("uz", "SimpleSpeak", "<math><mi>W</mi></math>", "bosh harf dubl ve");
}

/// Capital and lowercase mathematical x are distinguishable.
#[test]
fn latin_x() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>x</mi></math>", "iks")?;
    return test("uz", "SimpleSpeak", "<math><mi>X</mi></math>", "bosh harf iks");
}

/// Capital and lowercase mathematical y are distinguishable.
#[test]
fn latin_y() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>y</mi></math>", "igrek")?;
    return test("uz", "SimpleSpeak", "<math><mi>Y</mi></math>", "bosh harf igrek");
}

/// Capital and lowercase mathematical z are distinguishable.
#[test]
fn latin_z() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>z</mi></math>", "zet")?;
    return test("uz", "SimpleSpeak", "<math><mi>Z</mi></math>", "bosh harf zet");
}

/// Speak the lowercase Greek symbol α by name.
#[test]
fn greek_alfa() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>α</mi></math>", "alfa");
}

/// Speak the lowercase Greek symbol β by name.
#[test]
fn greek_beta() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>β</mi></math>", "beta");
}

/// Speak the lowercase Greek symbol γ by name.
#[test]
fn greek_gamma() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>γ</mi></math>", "gamma");
}

/// Speak the lowercase Greek symbol δ by name.
#[test]
fn greek_delta() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>δ</mi></math>", "delta");
}

/// Speak the lowercase Greek symbol ε by name.
#[test]
fn greek_epsilon() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ε</mi></math>", "epsilon");
}

/// Speak the lowercase Greek symbol ζ by name.
#[test]
fn greek_dzeta() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ζ</mi></math>", "dzeta");
}

/// Speak the lowercase Greek symbol η by name.
#[test]
fn greek_eta() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>η</mi></math>", "eta");
}

/// Speak the lowercase Greek symbol θ by name.
#[test]
fn greek_teta() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>θ</mi></math>", "teta");
}

/// Speak the lowercase Greek symbol ι by name.
#[test]
fn greek_yota() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ι</mi></math>", "yota");
}

/// Speak the lowercase Greek symbol κ by name.
#[test]
fn greek_kappa() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>κ</mi></math>", "kappa");
}

/// Speak the lowercase Greek symbol λ by name.
#[test]
fn greek_lambda() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>λ</mi></math>", "lambda");
}

/// Speak the lowercase Greek symbol μ by name.
#[test]
fn greek_myu() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>μ</mi></math>", "myu");
}

/// Speak the lowercase Greek symbol ν by name.
#[test]
fn greek_nyu() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ν</mi></math>", "nyu");
}

/// Speak the lowercase Greek symbol ξ by name.
#[test]
fn greek_ksi() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ξ</mi></math>", "ksi");
}

/// Speak the lowercase Greek symbol ο by name.
#[test]
fn greek_omikron() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ο</mi></math>", "omikron");
}

/// Speak the lowercase Greek symbol π by name.
#[test]
fn greek_pi() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>π</mi></math>", "pi");
}

/// Speak the lowercase Greek symbol ρ by name.
#[test]
fn greek_ro() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ρ</mi></math>", "ro");
}

/// Speak the lowercase Greek symbol σ by name.
#[test]
fn greek_sigma() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>σ</mi></math>", "sigma");
}

/// Speak the lowercase Greek symbol τ by name.
#[test]
fn greek_tau() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>τ</mi></math>", "tau");
}

/// Speak the lowercase Greek symbol υ by name.
#[test]
fn greek_ipsilon() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>υ</mi></math>", "ipsilon");
}

/// Speak the lowercase Greek symbol φ by name.
#[test]
fn greek_fi() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>φ</mi></math>", "fi");
}

/// Speak the lowercase Greek symbol χ by name.
#[test]
fn greek_xi() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>χ</mi></math>", "xi");
}

/// Speak the lowercase Greek symbol ψ by name.
#[test]
fn greek_psi() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ψ</mi></math>", "psi");
}

/// Speak the lowercase Greek symbol ω by name.
#[test]
fn greek_omega() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi>ω</mi></math>", "omega");
}

/// Mathematical Greek variants and operators keep their plain symbol names.
#[test]
fn styled_greek_and_operators() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>𝜖</mi></math>", "epsilon")?;
    test("uz", "SimpleSpeak", "<math><mi>𝛁</mi></math>", "nabla")?;
    return test("uz", "SimpleSpeak", "<math><mi>𝜕</mi></math>", "xususiy differensial belgisi");
}
