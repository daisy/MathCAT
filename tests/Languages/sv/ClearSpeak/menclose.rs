use crate::common::*;
use anyhow::Result;

#[test]
fn menclose_actuarial() -> Result<()> {
    let expr = "<math>
                    <menclose notation='actuarial'>  <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "aktuariell symbol, omsluter 3 plus 2 i, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_box() -> Result<()> {
    let expr = "<math>
                    <menclose notation='box circle'>  <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "box, cirkel, omsluter 3 plus 2 i, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_left() -> Result<()> {
    let expr = "<math>
                    <menclose notation='left'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "linje vänster, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_right() -> Result<()> {
    let expr = "<math>
                    <menclose notation='right'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "linje höger, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_top_bottom() -> Result<()> {
    let expr = "<math>
                    <menclose notation='top bottom'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    // NEEDS VERIFICATION: this now uses the words in the munderover rule, not those in the menclose rule
    test("sv", "ClearSpeak", expr, "kommenterat uttryck 3 halva, med kommentar under, streck, och kommentar över, streck, slut kommentar")?;
    return Ok(());

}

#[test]
fn menclose_updiagonalstrike() -> Result<()> {
    let expr = "<math>
                    <menclose notation='updiagonalstrike'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "diagonal uppåt, överstrykning, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_downdiagonalstrike() -> Result<()> {
    let expr = "<math>
                    <menclose notation='downdiagonalstrike'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "diagonal nedåt, överstrykning, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_cross_out() -> Result<()> {
    let expr = "<math>
                    <menclose notation='updiagonalstrike downdiagonalstrike'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "kryss, överstrykning, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_vertical_horizontal_strike() -> Result<()> {
    let expr = "<math>
                    <menclose notation='verticalstrike horizontalstrike'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "vertikal, horisontell, överstrykning, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_leftarrow() -> Result<()> {
    let expr = "<math>
                    <menclose notation='leftarrow'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "vänster-pil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_right_up_down_arrow() -> Result<()> {
    let expr = "<math>
                    <menclose notation=' rightarrow downarrow  uparrow  '> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "uppåt-pil, nedåt-pil, höger-pil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_northeastarrow() -> Result<()> {
    let expr = "<math>
                    <menclose notation='northeastarrow'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "nordost-pil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_other_single_arrows() -> Result<()> {
    let expr = "<math>
                    <menclose notation='northwestarrow southwestarrow southeastarrow'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "sydost-pil, sydväst-pil, nordväst-pil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_northwestsoutheastarrow() -> Result<()> {
    let expr = "<math>
                    <menclose notation='northwestsoutheastarrow'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "dubbelriktad diagonal nedåtpil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_other_double_arrows() -> Result<()> {
    let expr = "<math>
                    <menclose notation='updownarrow leftrightarrow northeastsouthwestarrow'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "dubbelriktad vertikal pil, dubbelriktad horisontell pil, dubbelriktad diagonal uppåtpil, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_madrub() -> Result<()> {
    let expr = "<math>
                    <menclose notation='madrub'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "arabisk fakultet, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_phasorangle() -> Result<()> {
    let expr = "<math>
                    <menclose notation='phasorangle'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "fasorvinkel, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_circle_phasorangle() -> Result<()> {
    let expr = "<math>
                    <menclose notation='phasorangle circle'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "cirkel, fasorvinkel, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_longdiv() -> Result<()> {
    let expr = "<math>
                    <menclose notation='longdiv'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "lång division, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_longdiv_default() -> Result<()> {
    let expr = "<math>
                    <menclose> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "lång division, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_longdiv_empty_string() -> Result<()> {
    let expr = "<math>
                    <menclose notation=''> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "lång division, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_longdiv_whitespace_string() -> Result<()> {
    let expr = "<math>
                    <menclose notation='  '> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "lång division, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn menclose_radical() -> Result<()> {
    let expr = "<math>
                    <menclose notation='radical'> <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    test("sv", "ClearSpeak", expr, "kvadratrot, omsluter 3 halva, slut omslutning")?;
    return Ok(());

}

#[test]
fn simple_speak_menclose_top_bottom() -> Result<()> {
    let expr = "<math>
                    <menclose notation='top bottom'>  <mfrac><mn>3</mn><mn>2</mn></mfrac> </menclose>
                </math>";
    // NEEDS VERIFICATION: this now uses the words in the munderover rule, not those in the menclose rule
    test("sv", "SimpleSpeak", expr, "kommenterat uttryck 3 halva, med kommentar under, streck, och kommentar över, streck, slut kommentar")?;
    return Ok(());

}

/// Purpose: a menclose with only a line on the top or the bottom is spoken like a bar over or under its contents.
#[test]
fn menclose_only_top_or_bottom() -> Result<()> {
    // NEEDS VERIFICATION by a Swedish speaker
    test("sv", "ClearSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "x streck")?;
    // NEEDS VERIFICATION by a Swedish speaker
    test("sv", "ClearSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "kommenterat uttryck 3 halva, med kommentar under, streck, slut kommentar")?;
    return Ok(());
}
