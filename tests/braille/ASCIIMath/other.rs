// Other tests for LaTeX generation
use crate::common::*;
use anyhow::Result;


#[test]
fn menclose_strikes () -> Result<()> {
    let expr = r#"<math><menclose notation='updiagonalstrike downdiagonalstrike verticalstrike horizontalstrike'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("ASCIIMath", expr, r"\cancel(x)")?;
    return Ok(());

}

#[test]
fn menclose_box_and_circle () -> Result<()> {
    let expr = r#"<math><menclose notation='box circle'>
        <mi>x</mi>
    </menclose></math>"#;
    // box and circle aren't part of ASCIIMath
    test_braille("ASCIIMath", expr, r"|overline(underline(x))|")?;
    return Ok(());

}

#[test]
fn menclose_sides () -> Result<()> {
    let expr = r#"<math>
        <menclose notation='left right '><mi>x</mi> </menclose>
        <menclose notation='top bottom'><mi>x</mi> </menclose>
    </math>"#;
    test_braille("ASCIIMath", expr, r"|x|overline(underline(x))")?;
    return Ok(());

}

#[test]
fn menclose_all_sides() -> Result<()> {
    let expr = r#"<math><menclose notation='left right top bottom'>
        <mi>x</mi>
    </menclose></math>"#;
    test_braille("ASCIIMath", expr, r"|overline(underline(x))|")?;
    return Ok(());

}

#[test]
fn menclose_diagonal_arrows() -> Result<()> {
    let expr = r#"<math><menclose notation='northeastarrow southeastarrow southwestarrow northwestarrow'>
        <mi>x</mi>
    </menclose></math>"#;
    // arrows aren't part of ASCIIMath
    test_braille("ASCIIMath", expr, r"x")?;
    return Ok(());

}

#[test]
fn menclose_double_arrows() -> Result<()> {
    // extra spaces are deliberate -- they shouldn't make a difference
    let expr = r#"<math><menclose notation='updownarrow leftrightarrow northeastsouthwestarrow  northwestsoutheastarrow '>
        <mi>x</mi></menclose></math>"#;
    // arrows aren't part of ASCIIMath
    test_braille("ASCIIMath", expr, r"x")?;
    return Ok(());

}

#[test]
fn menclose_horiz_and_vert_arrows() -> Result<()> {
    let expr = r#"<math><menclose notation='uparrow downarrow leftarrow rightarrow'>
        <mi>x</mi>
    </menclose></math>"#;
    // arrows aren't part of ASCIIMath
    test_braille("ASCIIMath", expr, r"x")?;
    return Ok(());

}


#[test]
fn char_test() -> Result<()> {
    let expr = r#"<math>
        <mstyle displaystyle="true">
            <mstyle mathvariant="bold"><mi>A</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="double-struck"><mi>A</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="double-struck"><mi>C</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="script"><mi>l</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="script"><mi>P</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="monospace"><mi>X</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="fraktur"><mi>H</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="fraktur"><mi>z</mi></mstyle><mo>,</mo>
            <mstyle mathvariant="sans-serif"><mi>t</mi></mstyle><mo>,</mo>
            <mi>x</mi><mo>,</mo><mi>h</mi>
        </mstyle>
    </math>"#;
    test_braille("ASCIIMath", expr, r"bb A, bbb A, CC, cc l, cc P, tt X, fr H, fr z, sf t, x, h")?;
    return Ok(());

}

#[test]
fn quadratic_formula() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi>
        <mo>=</mo>
        <mfrac>
        <mrow>
            <mo>-</mo>
            <mi>b</mi>
            <mo>&#xB1;</mo>
            <msqrt><mrow><msup><mi>b</mi><mn>2</mn></msup><mo>-</mo><mn>4</mn><mi>a</mi><mi>c</mi></mrow></msqrt>
        </mrow>
        <mrow><mn>2</mn><mi>a</mi></mrow>
        </mfrac>
    </math>"#;
    test_braille("ASCIIMath", expr, r"x = (-b+-sqrt(b^2-4ac))/(2a)")?;
    return Ok(());

}

#[test]
fn porportional() -> Result<()> {
    let expr = r#"<math>
        <mi>a</mi>
        <mo>&#x221D;</mo>
        <mi>b</mi>
    </math>"#;
    test_braille("ASCIIMath", expr, r"a prop b")?;
    return Ok(());

}

#[test]
fn bracketing() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi>
        <mo>=</mo>
        <mrow>
        <mo>&#x2329;</mo>
        <mrow>
            <mo>&#x230A;</mo>
            <mrow><mo>|</mo><mrow><mi>a</mi><mo>-</mo><mi>b</mi></mrow><mo>|</mo></mrow>
            <mo>&#x230B;</mo>
        </mrow>
        <mo>&#x232A;</mo>
        </mrow>
    </math>"#;
    test_braille("ASCIIMath", expr, r"x = <<|__|a-b| __|>>")?;
    return Ok(());

}

#[test]
fn dydx() -> Result<()> {
    let expr = r#"<math>
        <mi>f</mi>
        <mo>&#x2032;</mo>
        <mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
        <mo>=</mo>
        <mfrac>
        <mrow><mi>d</mi><mi>y</mi></mrow>
        <mrow><mi>d</mi><mi>x</mi></mrow>
        </mfrac>
    </math>"#;
    test_braille("ASCIIMath", expr, r"f'(x) = dy/dx")?;
    return Ok(());

}

#[test]
fn dqdp() -> Result<()> {
    let expr = r#"<math>
        <mfrac>
        <mrow><mi>d</mi><mi>q</mi></mrow>
        <mrow><mi>d</mi><mi>p</mi></mrow>
        </mfrac>
    </math>"#;
    test_braille("ASCIIMath", expr, r"(dq)/(dp)")?;
    return Ok(());

}

#[test]
fn norm() -> Result<()> {
    let expr = r#"<math>
        <mo>&#x2225;</mo>
        <mover><mi>x</mi><mo stretchy="false">&#x2192;</mo></mover>
        <mo>&#x2225;</mo>
    </math>"#;
    test_braille("ASCIIMath", expr, r"norm(vec x)")?;
    return Ok(());

}

#[test]
fn above_and_below() -> Result<()> {
    let expr = r#"<math>
        <munder>
        <mrow><mn>1</mn><mo>+</mo><mn>2</mn></mrow>
        <mo>&#x23DF;</mo>
        </munder>
        <mo>,</mo>
        <mover>
        <mrow><mi>x</mi><mo>-</mo><mi>y</mi></mrow>
        <mo>&#x23DE;</mo>
        </mover>
        <mo>,</mo>
        <munder>
        <mrow><mo>&#x2192;</mo></mrow>
        <mrow><mi>x</mi><mo>&#x2192;</mo><mi>y</mi></mrow>
        </munder>
        <mo>,</mo>
        <mover>
        <mo>&#x21D0;</mo>
        <mrow><mi>x</mi><mo>&#x2192;</mo><mi>y</mi></mrow>
        </mover>
    </math>"#;
    test_braille("ASCIIMath", expr, r"ubrace(1+2), obrace(x-y), underset(x->y)(->), overset(x->y)(lArr)")?;
    return Ok(());

}

#[test]
fn dots_and_bars() -> Result<()> {
    let expr = r#"<math>
        <mover><mi>x</mi><mo>^</mo></mover>
        <mo>,</mo>
        <mover><mi>x</mi><mo>&#xAF;</mo></mover>
        <mo>,</mo>
        <munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x332;</mo></munder>
        <mo>,</mo>
        <mover><mstyle mathvariant="bold"><mi>x</mi></mstyle><mo>&#x2192;</mo></mover>
        <mo>,</mo>
        <mover><mi>x</mi><mo>.</mo></mover>
        <mo>,</mo>
        <mover><mi>y</mi><mo>..</mo></mover>
    </math>"#;
    test_braille("ASCIIMath", expr, r"hat x, bar x, ul(x+y), vec bb x, dot x, ddot y")?;
    return Ok(());

}

#[test]
fn backslash() -> Result<()> {
    let expr = r#"<math>
        <mi>a</mi>
        <mo>\</mo>
        <mi>b</mi>
    </math>"#;
    test_braille("ASCIIMath", expr, r"a\\b")?;
    return Ok(());

}

#[test]
fn text_and_space() -> Result<()> {
    let expr = r#"<math>
        <mi>a</mi>
        <mo>&#xA0;</mo>
        <mrow>
        <mtext>some text</mtext>
        </mrow>
        <mo>&#xA0;</mo>
        <mi>b</mi>
    </math>"#;
    test_braille("ASCIIMath", expr, r#"a\ text(some text) \ b"#)?;
    return Ok(());

}

#[test]
fn mixed_fraction() -> Result<()> {
    let expr = r#"<math><mn>2</mn><mfrac><mi>1</mi><mn>2</mn></mfrac></math>"#;
    test_braille("ASCIIMath", expr, r#"2 1/2"#)?;
    return Ok(());

}

#[test]
fn lim_subscript_bug_523() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">
        <mstyle displaystyle="true">
            <munder>
            <mo>lim</mo>
            <mrow>
                <mi>N</mi>
                <mo>&#x2192;</mo>
                <mo>&#x221E;</mo>
            </mrow>
            </munder>
            <mrow>
            <munderover>
                <mo>&#x2211;</mo>
                <mrow>
                <mi>i</mi>
                <mo>=</mo>
                <mn>0</mn>
                </mrow>
                <mi>N</mi>
            </munderover>
            </mrow>
        </mstyle>
    </math>"#;
    test_braille("ASCIIMath", expr, r#"lim_(N->oo) sum_(i=0)^N"#)?;
    return Ok(());
}


#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
    test_braille("ASCIIMath",expr, "dot x+ddot x+overset(...)(x)")?;
  return Ok(());
}

#[test]
fn gather_lines_use_invisible_fences() -> Result<()> {
    // `{:` `:}` is a matrix with no visible fences.
    let expr = r#"<math><mtable intent=":lines">
        <mtr><mtd><mi>a</mi><mo>+</mo><mi>b</mi><mo>=</mo><mi>c</mi></mtd></mtr>
        <mtr><mtd><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mn>2</mn></msup></mtd></mtr>
    </mtable></math>"#;
    test_braille("ASCIIMath", expr, "{:[a+b=c], [E=mc^2]:}")?;
    return Ok(());
}

#[test]
fn invisible_parens_around_fraction_1032() -> Result<()> {
    // Reverse MathML differs from the forward source; see the overrides file.
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">
        <mstyle displaystyle="true">
            <msup>
            <mrow>
                <mfrac>
                <mi>a</mi>
                <mi>b</mi>
                </mfrac>
            </mrow>
            <mn>2</mn>
            </msup>
        </mstyle>
        </math>"#;
        test_braille("ASCIIMath", expr, r#"{:a/b:}^2"#)?;
    Ok(())
}

#[test]
fn invisible_parens_mmultiscripts() -> Result<()> {
    // Reverse MathML differs from the forward source; see the overrides file.
    let expr = r#"<math display='block'>
        <mmultiscripts displaystyle='true' data-changed='added' data-chem-formula='6'>
            <mtext data-chem-element='1'>U</mtext>
            <mprescripts></mprescripts>
            <mn>92</mn>
            <mn>235</mn>
        </mmultiscripts>
        </math>"#;
        test_braille("ASCIIMath", expr, r#"{::}_92^235"U""#)?;
    Ok(())
}

#[test]
fn nbsp_thousands_in_mn() -> Result<()> {
    let expr = r#"<math><mn>10&#xA0;000</mn></math>"#;
    test_braille("ASCIIMath", expr, r#"10\ 000"#)?;
    return Ok(());
}

#[test]
fn nbsp_in_mtext_and_mn() -> Result<()> {
    // NBSP inside mtext is a plain space in text(...); NBSP inside mn stays a forced `\ `.
    let expr = r#"<math>
        <mtext>My&#xA0;answer:&#xA0;</mtext>
        <mn>10&#xA0;000</mn>
    </math>"#;
    test_braille("ASCIIMath", expr, r#"text(My answer: ) 10\ 000"#)?;
    return Ok(());
}

#[test]
fn undefined_char_is_written_as_is() -> Result<()> {
    // ASCIIMath has no name for a capital Alpha or for an emoji; they are written as themselves, not spelled in hex.
    let expr = r#"<math><mi>Α</mi><mo>+</mo><mn>1</mn></math>"#;
    test_braille("ASCIIMath", expr, r"Α+1")?;
    let expr = r#"<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>"#;
    test_braille("ASCIIMath", expr, r"x😀y")?;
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
    test_braille("ASCIIMath", &ammonia_with(EQUILIBRIUM), "N_2+3H_2🣑2NH_3")?;
    test_braille("ASCIIMath", &ammonia_with(BIASED_RIGHT), "N_2+3H_2🣒2NH_3")?;
    test_braille("ASCIIMath", &ammonia_with(BIASED_LEFT), "N_2+3H_2🣓2NH_3")?;
    return Ok(());
}

#[test]
fn mod_prefix_and_infix() -> Result<()> {
    // "mod" must not run into the letters around it.
    // Prefix "(mod n)": spaces keep it from joining the letters.
    test_braille("ASCIIMath", "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>", r"10 -= 1(mod n)")?;
    // Infix "a mod n" and "10 mod 3": spaced on both sides, as in print.
    test_braille("ASCIIMath", "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>", r"a mod n")?;
    test_braille("ASCIIMath", "<math><mn>10</mn><mi>mod</mi><mn>3</mn><mo>=</mo><mn>1</mn></math>", r"10 mod 3 = 1")?;
    return Ok(());
}

#[test]
fn munderover_different_scripts() -> Result<()> {
    // Both the script above and the script below should be in the output when they aren't bars or limits.
    let expr = r#"<math><munderover><mi>x</mi><mi>a</mi><mi>b</mi></munderover></math>"#;
    test_braille("ASCIIMath", expr, r"overset(b)(underset(a)(x))")?;
    return Ok(());
}

#[test]
fn degree_sign() -> Result<()> {
    // Issue #1331: mi, mo, and an explicit superscript all need one superscript circle.
    test_braille("ASCIIMath", "<math><mn>180</mn><mi>&#x00B0;</mi></math>", "180^@")?;
    test_braille("ASCIIMath", "<math><mn>180</mn><mo>°</mo></math>", "180^@")?;
    test_braille("ASCIIMath", "<math><msup><mn>180</mn><mo>°</mo></msup></math>", "180^@")?;
    return Ok(());
}

#[test]
fn degree_sign_localized() -> Result<()> {
    // Keep German's degree sign and use it for Norwegian (MathCAT's pack is nb), including regional tags.
    let expr = "<math><mn>180</mn><mi>°</mi></math>";
    for language in ["de", "nb", "no", "nn", "de-DE", "nb-NO", "no-NO", "nn-NO"] {
        test_braille_prefs("ASCIIMath", vec![("Language", language)], expr, "180°")?;
    }
    let expr = "<math><msup><mn>180</mn><mo>°</mo></msup></math>";
    test_braille_prefs("ASCIIMath", vec![("Language", "de")], expr, "180°")?;
    return Ok(());
}

#[test]
fn degree_sign_other_language() -> Result<()> {
    // Localized exceptions must not affect another language or the ordinary circle operator.
    let expr = "<math><mn>180</mn><mo>°</mo></math>";
    test_braille_prefs("ASCIIMath", vec![("Language", "fr")], expr, "180^@")?;
    test_braille("ASCIIMath", "<math><mi>f</mi><mo>∘</mo><mi>g</mi></math>", "f@g")?;
    return Ok(());
}

#[test]
fn degree_sign_subsuperscript() -> Result<()> {
    // A degree above a subscripted variable needs one caret, including collapsed wrappers.
    for language in ["en", "fr"] {
        for expr in [
            "<math><msubsup><mi>x</mi><mn>1</mn><mo>°</mo></msubsup></math>",
            "<math><msubsup><mi>x</mi><mn>1</mn><mi>°</mi></msubsup></math>",
            "<math><msubsup><mi>x</mi><mn>1</mn><mrow><mo>°</mo></mrow></msubsup></math>",
            "<math><msubsup><mi>x</mi><mn>1</mn><mstyle><mi>°</mi></mstyle></msubsup></math>",
        ] {
            test_braille_prefs("ASCIIMath", vec![("Language", language)], expr, "x_1^@")?;
        }
    }
    return Ok(());
}

#[test]
fn degree_sign_subsuperscript_localized() -> Result<()> {
    // The degree character itself marks the superscript in German and Norwegian.
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mo>°</mo></msubsup></math>";
    for language in ["de", "nb"] {
        test_braille_prefs("ASCIIMath", vec![("Language", language)], expr, "x_1°")?;
    }
    return Ok(());
}

#[test]
fn degree_sign_subsuperscript_preserves_other_scripts() -> Result<()> {
    // Ordinary exponents and primes keep their caret; fractional bases keep their grouping.
    test_braille("ASCIIMath", "<math><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></math>", "x_1^2")?;
    test_braille("ASCIIMath", "<math><msubsup><mi>x</mi><mn>1</mn><mo>′</mo></msubsup></math>", "x_1^'")?;
    test_braille("ASCIIMath", "<math><msubsup><mfrac><mi>a</mi><mi>b</mi></mfrac><mn>1</mn><mo>°</mo></msubsup></math>", "{:a/b:}_1^@")?;
    // A radical whose text is ° still needs the outer exponent.
    test_braille_prefs("ASCIIMath", vec![("Language", "de")], "<math><msubsup><mi>x</mi><mn>1</mn><msqrt><mo>°</mo></msqrt></msubsup></math>", "x_1^(sqrt(°))")?;
    return Ok(());
}
