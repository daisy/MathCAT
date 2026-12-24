// Other tests for LaTeX generation
use crate::common::*;
use anyhow::Result;


#[test]
fn menclose_strikes () -> Result<()> {
    let expr = r#"<math><menclose notation='updiagonalstrike downdiagonalstrike verticalstrike horizontalstrike'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("LaTeX", expr, r"\overwrite{\overwrite{\overwrite{\overwrite{x}{\senwline}}{\neswline}}{\vline}}{\hline}")?;
    return Ok(());

}

#[test]
fn menclose_box_and_circle () -> Result<()> {
    let expr = r#"<math><menclose notation='box circle'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("LaTeX", expr, r"\boxed{\circle{x}}")?;
    return Ok(());

}

#[test]
fn menclose_sides () -> Result<()> {
    let expr = r#"<math>
        <menclose notation='left right '><mi>x</mi> </menclose>
        <menclose notation='top bottom'><mi>x</mi> </menclose>
    </math>"#;
    test_braille("LaTeX", expr, r"|x|\overline{\underline{x}}")?;
    return Ok(());

}

#[test]
fn menclose_all_sides() -> Result<()> {
    let expr = r#"<math><menclose notation='left right top bottom'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("LaTeX", expr, r"\boxed{x}")?;
    return Ok(());

}

#[test]
fn menclose_diagonal_arrows() -> Result<()> {
    let expr = r#"<math><menclose notation='northeastarrow southeastarrow southwestarrow northwestarrow'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("LaTeX", expr, r"\overwrite{\overwrite{\overwrite{\overwrite{x}{\nearrow}}{\searrow}}{\swarrow}}{\nwarrow}")?;
    return Ok(());

}

#[test]
fn menclose_double_arrows() -> Result<()> {
    // extra spaces are deliberate -- they shouldn't make a difference
    let expr = r#"<math><menclose notation='updownarrow leftrightarrow northeastsouthwestarrow  northwestsoutheastarrow '>
        <mi>x</mi></menclose></math>"#;
    test_braille("LaTeX", expr, r"\overwrite{\overwrite{\overwrite{\overwrite{x}{\updownarrow}}{\longleftrightarrow}}{\neswarrow}}{\nwsearrow}")?;
    return Ok(());

}

#[test]
fn menclose_horiz_and_vert_arrows() -> Result<()> {
    let expr = r#"<math><menclose notation='uparrow downarrow leftarrow rightarrow'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("LaTeX", expr, r"\overwrite{\overwrite{\overwrite{\overwrite{x}{\longleftarrow}}{\longrightarrow}}{\uparrow}}{\downarrow}")?;
    return Ok(());
}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
    test_braille("LaTeX",expr, r"\dot{x} + \ddot{x} + \overset{...}{x}")?;
    return Ok(());
}

#[test]
fn gather_lines_keep_begin_end() -> Result<()> {
    // A bare table of equations is a gather. The intent is what names the environment.
    let expr = r#"<math><mtable intent=":lines"><mtr><mtd><mi>a</mi><mo>+</mo><mi>b</mi><mo>=</mo><mi>c</mi></mtd></mtr>
        <mtr><mtd><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>z</mi><mn>2</mn></msup><mo>=</mo><msup><mi>r</mi><mn>2</mn></msup></mtd></mtr>
        <mtr><mtd><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mn>2</mn></msup></mtd></mtr></mtable></math>"#;
    test_braille(
        "LaTeX",
        expr,
        r"\begin{gather} a +b =c \\ x^2 +y^2 +z^2 =r^2 \\ E =mc^2 \end{gather}",
    )?;
    let matrix = r#"<math><mtable intent=":matrix"><mtr><mtd><mi>a</mi></mtd></mtr></mtable></math>"#;
    test_braille("LaTeX", matrix, r"\begin{matrix} a \end{matrix}")?;
    let pmatrix = r#"<math><mrow><mo>(</mo><mtable intent=":matrix"><mtr><mtd><mi>a</mi></mtd></mtr></mtable>
        <mo>)</mo></mrow></math>"#;
    test_braille("LaTeX", pmatrix, r"\begin{pmatrix} a \end{pmatrix}")?;
    let cases = r#"<math><mrow><mo>{</mo><mtable intent=":piecewise"><mtr><mtd><mi>a</mi></mtd></mtr>
        <mtr><mtd><mi>b</mi></mtd></mtr></mtable></mrow></math>"#;
    test_braille("LaTeX", cases, r"\begin{cases} a \\ b \end{cases}")?;
    return Ok(());
}

#[test]
fn undefined_char_is_written_as_is() -> Result<()> {
    // LaTeX has no command for an emoji; it is written as itself, not spelled in hex.
    let expr = r#"<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>"#;
    test_braille("LaTeX", expr, r"x 😀y")?;
    return Ok(());
}

#[test]
fn mmultiscripts_single_char_scripts () -> Result<()> {
    // single-character scripts must still get "_" and "^" (they were dropped, giving "x2a")
    let expr = r#"<math><mmultiscripts><mi>x</mi><mn>2</mn><mi>a</mi></mmultiscripts></math>"#;
    test_braille("LaTeX", expr, r"x_2^a")?;
    return Ok(());
}

#[test]
fn mmultiscripts_prescripts () -> Result<()> {
    // prescripts get "_"/"^" and an empty base "{}" so they don't attach to what comes before
    let expr = r#"<math><mi>y</mi><mo>+</mo>
        <mmultiscripts><mi>x</mi><mprescripts/><mn>1</mn><mn>2</mn></mmultiscripts></math>"#;
    test_braille("LaTeX", expr, r"y +{}_1^2x")?;
    return Ok(());
}

#[test]
fn mmultiscripts_prescripts_first_in_mrow () -> Result<()> {
    // the mmultiscripts is first in its mrow, but there is still something before it (the arrow)
    let expr = r#"<math><mi>y</mi><mo>→</mo>
        <mrow><mmultiscripts><mi>x</mi><mprescripts/><mn>7</mn><mn>14</mn></mmultiscripts><mo>+</mo>
        <mi>z</mi></mrow></math>"#;
    test_braille("LaTeX", expr, r"y \to {}_7^{14}x +z")?;
    return Ok(());
}

/// N₂ + 3H₂, the arrow, 2NH₃
fn ammonia_with(arrow: &str) -> String {
    return format!(r#"<math><mrow><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><mn>3</mn>
        <msub><mi mathvariant="normal">H</mi><mn>2</mn></msub>{arrow}<mn>2</mn><mi mathvariant="normal">N</mi>
        <msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></mrow></math>"#);
}

/// MathJax 3's MathML for mhchem's arrows, which have no character of their own in MathJax 3: a long harpoon is an mrow
/// of the harpoon and a "-". `<<=>`'s short upper harpoon has a `\vphantom{-}` before it, which canonicalization removes.
const EQUILIBRIUM: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_RIGHT: &str = r#"<mover><mo>↽</mo><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_LEFT: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow>
        <mrow><mpadded width="0"><mphantom><mo>-</mo></mphantom></mpadded><mo>⇀</mo></mrow></mover>"#;

#[test]
fn mhchem_mathjax3_equilibrium_arrows() -> Result<()> {
    // <=> is U+1F8D1 (both harpoons long), <=>> U+1F8D2 (the upper, rightwards one long), <<=> U+1F8D3 (the lower one long)
    test_braille("LaTeX", &ammonia_with(EQUILIBRIUM), "N_2 +3H_2 🣑 2NH_3")?;
    test_braille("LaTeX", &ammonia_with(BIASED_RIGHT), "N_2 +3H_2 🣒 2NH_3")?;
    test_braille("LaTeX", &ammonia_with(BIASED_LEFT), "N_2 +3H_2 🣓 2NH_3")?;
    return Ok(());
}

#[test]
fn mod_prefix_and_infix() -> Result<()> {
    // "mod" must not run into the letters around it.
    // Prefix "(mod n)": \bmod works as a prefix too.
    test_braille("LaTeX", "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>", r"10 \equiv 1(\bmod n)")?;
    // Infix "a mod n" and "10 mod 3": spaced on both sides, as in print.
    test_braille("LaTeX", "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>", r"a \bmod n")?;
    test_braille("LaTeX", "<math><mn>10</mn><mi>mod</mi><mn>3</mn><mo>=</mo><mn>1</mn></math>", r"10 \bmod 3 =1")?;
    return Ok(());
}

#[test]
fn munderover_different_scripts() -> Result<()> {
    // Both the script above and the script below should be in the output when they aren't bars or limits.
    let expr = r#"<math><munderover><mi>x</mi><mi>a</mi><mi>b</mi></munderover></math>"#;
    test_braille("LaTeX", expr, r"\overset{b}{\underset{a}{x}}")?;
    return Ok(());
}
