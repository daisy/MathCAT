/// Tests for geometry listed in intent
///   ABC as mtext and as separated letters
use crate::common::*;
use anyhow::Result;

#[test]
fn arc() -> Result<()> {
  let expr = "<math>  <mover><mrow><mi>B</mi><mi>C</mi></mrow><mo>⌒</mo></mover> </math>";
  test("es", "SimpleSpeak", expr, "arco mayúscula b mayúscula c")?;
  return Ok(());

}

#[test]
fn ray() -> Result<()> {
  let expr = "<math> <mover><mrow><mi>X</mi><mi>Y</mi></mrow><mo>&#xAF;</mo></mover> </math>";
  test("es", "SimpleSpeak", expr, "el segmento mayúscula x mayúscula y")?;
  return Ok(());

}

#[test]
fn arc_mtext() -> Result<()> {
  let expr = "<math> <mover><mtext>BC</mtext><mo>⌒</mo></mover> </math>";
  test("es", "SimpleSpeak", expr, "arco mayúscula b mayúscula c")?;
  return Ok(());

}

#[test]
fn ray_mtext() -> Result<()> {
  let expr = "<math> <mover><mtext>XY</mtext><mo>→</mo></mover> </math>";
  test("es", "SimpleSpeak", expr, "semirrecta mayúscula x mayúscula y")?;
  return Ok(());

}

#[test]
fn measured_angle() -> Result<()> {
    // ∡ se lee «medida del ángulo» (∠ es «ángulo»)
    test("es", "SimpleSpeak", "<math><mo>∡</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>", "medida del ángulo; mayúscula a mayúscula b mayúscula c")?;
    test("es", "SimpleSpeak", "<math><mo>∠</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>", "ángulo, mayúscula a mayúscula b mayúscula c")?;
    return Ok(());
}
