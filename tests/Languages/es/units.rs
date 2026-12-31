/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

// The basic layout of the tests is:
// 1. Sweep through all the SI prefixes
// 2. Sweep through each group of SI units
//    a) with both singular and plural without prefixes
//    b) with both singular and plural with one prefix
// 3. Sweep through each group of units that don't take SI prefixes
// These are broken into chunks so it is easier to see errors, when there are errors

#[test]
fn prefix_sweep() -> Result<()> {
    let expr = r#"<math>
        <mi intent=":unit">Qg</mi><mo>,</mo>
        <mi intent=":unit">Rg</mi><mo>,</mo>
        <mi intent=":unit">Yg</mi><mo>,</mo>
        <mi intent=":unit">Zg</mi><mo>,</mo>
        <mi intent=":unit">Eg</mi><mo>,</mo>
        <mi intent=":unit">Pg</mi><mo>,</mo>
        <mi intent=":unit">Tg</mi><mo>,</mo>
        <mi intent=":unit">Gg</mi><mo>,</mo>
        <mi intent=":unit">Mg</mi><mo>,</mo>
        <mi intent=":unit">kg</mi><mo>,</mo>
        <mi intent=":unit">hg</mi><mo>,</mo>
        <mi intent=":unit">dag</mi><mo>,</mo>
        <mi intent=":unit">dg</mi><mo>,</mo>
        <mi intent=":unit">cg</mi><mo>,</mo>
        <mi intent=":unit">mg</mi><mo>,</mo>
        <mi intent=":unit">µg</mi><mo>,</mo>
        <mi intent=":unit">ng</mi><mo>,</mo>
        <mi intent=":unit">pg</mi><mo>,</mo>
        <mi intent=":unit">fg</mi><mo>,</mo>
        <mi intent=":unit">ag</mi><mo>,</mo>
        <mi intent=":unit">zg</mi><mo>,</mo>
        <mi intent=":unit">yg</mi><mo>,</mo>
        <mi intent=":unit">rg</mi><mo>,</mo>
        <mi intent=":unit">qg</mi>
        </math>"#;
    test("es", "SimpleSpeak", expr, 
        "quettagramo coma, ronnagramo coma, yottagramo coma, zettagramo coma, exagramo coma, petagramo coma, teragramo coma, gigagramo coma, megagramo coma, kilogramo coma, hectogramo coma, decagramo coma, decigramo coma, centigramo coma, miligramo coma, microgramo coma, nanogramo coma, picogramo coma, femtogramo coma, attogramo coma, zeptogramo coma, yoctogramo coma, rontogramo coma, quectogramo")?;
                return Ok(());

}

#[test]
fn compatibility_unit_chars() -> Result<()> {
  // "㎡", "㎏", "㎨"... con intent ":unit" se leen como "m²", "kg", "m/s²", con singular y plural
  test("es", "SimpleSpeak", "<math><mn>25</mn><mi intent=':unit'>㎡</mi></math>", "25 metros cuadrados")?;
  test("es", "SimpleSpeak", "<math><mn>1</mn><mi intent=':unit'>㎡</mi></math>", "un metro cuadrado")?;
  test("es", "SimpleSpeak", "<math><mn>1</mn><mi intent=':unit'>㎏</mi></math>", "un kilogramo")?;
  test("es", "SimpleSpeak", "<math><mn>3</mn><mtext intent=':unit'>㎧</mtext></math>", "3 metros por segundo")?;
  test("es", "SimpleSpeak", "<math><mn>5</mn><mi intent=':unit'>㏀</mi></math>", "5 kiloohmios")?;
  // sin intent, el nombre del carácter
  test("es", "SimpleSpeak", "<math><mn>25</mn><mi>㎡</mi></math>", "25 metros cuadrados")?;
  return Ok(());
}

#[test]
fn si_base() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">A</mi><mo>,</mo><mn>2</mn><mi intent=":unit">A</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">cd</mi><mo>,</mo><mn>2</mn><mi intent=":unit">cd</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">K</mi><mo>,</mo><mn>2</mn><mi intent=":unit">K</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">K</mi><mo>,</mo><mn>2</mn><mi intent=":unit">K</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">g</mi><mo>,</mo><mn>2</mn><mi intent=":unit">g</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">m</mi><mo>,</mo><mn>2</mn><mi intent=":unit">m</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">mol</mi><mo>,</mo><mn>2</mn><mi intent=":unit">mol</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">s</mi><mo>,</mo><mn>2</mn><mi intent=":unit">s</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">″</mi><mo>,</mo><mn>2</mn><mi intent=":unit">″</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">&quot;</mi><mo>,</mo><mn>2</mn><mi intent=":unit">&quot;</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">sec</mi><mo>,</mo><mn>2</mn><mi intent=":unit">sec</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un amperio, coma, 2 amperios, coma, una candela, coma, 2 candelas, coma, un kelvin, coma, 2 kelvins, coma, un kelvin, coma, 2 kelvins, coma, un gramo, coma, 2 gramos, coma, un metro, coma, 2 metros, coma, un mol, coma, 2 moles, coma, un segundo, coma, 2 segundos, coma, un segundo, coma, 2 segundos, coma, un segundo, coma, 2 segundos, coma, un segundo, coma, 2 segundos")?;
                return Ok(());

}

#[test]
fn si_base_with_prefixes() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">QA</mi><mo>,</mo><mn>2</mn><mi intent=":unit">RA</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Ycd</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Zcd</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">EK</mi><mo>,</mo><mn>2</mn><mi intent=":unit">PK</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">TK</mi><mo>,</mo><mn>2</mn><mi intent=":unit">GK</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Mg</mi><mo>,</mo><mn>2</mn><mi intent=":unit">kg</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">hm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dam</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">dmol</mi><mo>,</mo><mn>2</mn><mi intent=":unit">cmol</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">ms</mi><mo>,</mo><mn>2</mn><mi intent=":unit">µs</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">nsec</mi><mo>,</mo><mn>2</mn><mi intent=":unit">psec</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un quettaamperio, coma; 2 ronnaamperios, coma; una yottacandela, coma; 2 zettacandelas, coma; un exakelvin, coma; 2 petakelvins, coma; un terakelvin, coma; 2 gigakelvins, coma; un megagramo, coma; 2 kilogramos, coma, un hectómetro, coma, 2 decámetros, coma, un decimol, coma; 2 centimoles, coma; un milisegundo, coma; 2 microsegundos, coma; un nanosegundo, coma; 2 picosegundos")?;
                return Ok(());

}


#[test]
fn si_derived_1() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">Bq</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Bq</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">C</mi><mo>,</mo><mn>2</mn><mi intent=":unit">C</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">°C</mi><mo>,</mo><mn>2</mn><mi intent=":unit">°C</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">℃</mi><mo>,</mo><mn>2</mn><mi intent=":unit">℃</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">F</mi><mo>,</mo><mn>2</mn><mi intent=":unit">F</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Gy</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Gy</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">H</mi><mo>,</mo><mn>2</mn><mi intent=":unit">H</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Hz</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Hz</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">J</mi><mo>,</mo><mn>2</mn><mi intent=":unit">J</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">kat</mi><mo>,</mo><mn>2</mn><mi intent=":unit">kat</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">lm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">lm</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">lx</mi><mo>,</mo><mn>2</mn><mi intent=":unit">lx</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un becquerel, coma, 2 becquereles, coma, un culombio, coma, 2 culombios, coma; un grado Celsius, coma; 2 grados Celsius, coma; un grado Celsius, coma; 2 grados Celsius, coma, un faradio, coma, 2 faradios, coma, un gray, coma, 2 grays, coma, un henrio, coma, 2 henrios, coma, un hercio, coma, 2 hercios, coma, un julio, coma, 2 julios, coma, un katal, coma, 2 katales, coma, un lumen, coma, 2 lúmenes, coma, un lux, coma, 2 lux")?;
                return Ok(());

}

#[test]
fn si_derived_1_with_prefixes() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">QBq</mi><mo>,</mo><mn>2</mn><mi intent=":unit">RBq</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">YC</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ZC</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">EF</mi><mo>,</mo><mn>2</mn><mi intent=":unit">PF</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">TGy</mi><mo>,</mo><mn>2</mn><mi intent=":unit">GGy</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">MH</mi><mo>,</mo><mn>2</mn><mi intent=":unit">kH</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">daHz</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dHz</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">cJ</mi><mo>,</mo><mn>2</mn><mi intent=":unit">mJ</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">µkat</mi><mo>,</mo><mn>2</mn><mi intent=":unit">nkat</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">plm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">flm</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">alx</mi><mo>,</mo><mn>2</mn><mi intent=":unit">zlx</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">m°C</mi><mo>,</mo><mn>2</mn><mi intent=":unit">µ°C</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">p℃</mi><mo>,</mo><mn>2</mn><mi intent=":unit">n℃</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un quettabecquerel, coma; 2 ronnabecquereles, coma; un yottaculombio, coma; 2 zettaculombios, coma; un exafaradio, coma; 2 petafaradios, coma, un teragray, coma, 2 gigagrays, coma; un megahenrio, coma; 2 kilohenrios, coma; un decahercio, coma; 2 decihercios, coma; un centijulio, coma; 2 milijulios, coma; un microkatal, coma; 2 nanokatales, coma; un picolumen, coma; 2 femtolúmenes, coma, un attolux, coma, 2 zeptolux, coma; un miligrado Celsius, coma; 2 microgrados Celsius, coma; un picogrado Celsius, coma; 2 nanogrados Celsius")?;
                return Ok(());

}

#[test]
fn si_derived_2() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">N</mi><mo>,</mo><mn>2</mn><mi intent=":unit">N</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Ω</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Ω</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Ω</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Ω</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Pa</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Pa</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">S</mi><mo>,</mo><mn>2</mn><mi intent=":unit">S</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Sv</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Sv</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">T</mi><mo>,</mo><mn>2</mn><mi intent=":unit">T</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">V</mi><mo>,</mo><mn>2</mn><mi intent=":unit">V</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">W</mi><mo>,</mo><mn>2</mn><mi intent=":unit">W</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Wb</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Wb</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un newton, coma, 2 newtons, coma, un ohmio, coma, 2 ohmios, coma, un ohmio, coma, 2 ohmios, coma, un pascal, coma, 2 pascales, coma, un siemens, coma, 2 siemens, coma, un sievert, coma, 2 sieverts, coma, un tesla, coma, 2 teslas, coma, un voltio, coma, 2 voltios, coma, un vatio, coma, 2 vatios, coma, un weber, coma, 2 weberes")?;
                return Ok(());

}

#[test]
fn si_derived_2_with_prefixes() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">qN</mi><mo>,</mo><mn>2</mn><mi intent=":unit">rN</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">yΩ</mi><mo>,</mo><mn>2</mn><mi intent=":unit">zΩ</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">aΩ</mi><mo>,</mo><mn>2</mn><mi intent=":unit">fΩ</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">pPa</mi><mo>,</mo><mn>2</mn><mi intent=":unit">nPa</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">µS</mi><mo>,</mo><mn>2</mn><mi intent=":unit">mS</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">cSv</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dSv</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">daT</mi><mo>,</mo><mn>2</mn><mi intent=":unit">hT</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">kV</mi><mo>,</mo><mn>2</mn><mi intent=":unit">MV</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">GW</mi><mo>,</mo><mn>2</mn><mi intent=":unit">TW</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">PWb</mi><mo>,</mo><mn>2</mn><mi intent=":unit">EWb</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un quectonewton, coma; 2 rontonewtons, coma; un yoctoohmio, coma; 2 zeptoohmios, coma; un attoohmio, coma; 2 femtoohmios, coma; un picopascal, coma; 2 nanopascales, coma; un microsiemens, coma; 2 milisiemens, coma; un centisievert, coma; 2 decisieverts, coma; un decatesla, coma; 2 hectoteslas, coma; un kilovoltio, coma; 2 megavoltios, coma; un gigavatio, coma; 2 teravatios, coma; un petaweber, coma; 2 exaweberes")?;
                return Ok(());

}


#[test]
fn si_accepted() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">l</mi><mo>,</mo><mn>2</mn><mi intent=":unit">l</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">L</mi><mo>,</mo><mn>2</mn><mi intent=":unit">L</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">ℓ</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ℓ</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">t</mi><mo>,</mo><mn>2</mn><mi intent=":unit">t</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Da</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Da</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Np</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Np</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">u</mi><mo>,</mo><mn>2</mn><mi intent=":unit">u</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">eV</mi><mo>,</mo><mn>2</mn><mi intent=":unit">eV</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">rad</mi><mo>,</mo><mn>2</mn><mi intent=":unit">rad</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">sr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">sr</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">a</mi><mo>,</mo><mn>2</mn><mi intent=":unit">a</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">as</mi><mo>,</mo><mn>2</mn><mi intent=":unit">as</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">b</mi><mo>,</mo><mn>2</mn><mi intent=":unit">b</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">B</mi><mo>,</mo><mn>2</mn><mi intent=":unit">B</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Bd</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Bd</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un litro, coma, 2 litros, coma, un litro, coma, 2 litros, coma, un litro, coma, 2 litros, coma, una tonelada, coma, 2 toneladas, coma, un dalton, coma, 2 daltons, coma, un néper, coma, 2 néperes, coma; una unidad de masa atómica, coma; 2 unidades de masa atómica, coma; un electronvoltio, coma; 2 electronvoltios, coma, un radián, coma, 2 radianes, coma; un estereorradián, coma; 2 estereorradianes, coma, un año, coma, 2 años, coma; un segundo de arco, coma; 2 segundos de arco, coma, un bit, coma, 2 bits, coma, un byte, coma, 2 bytes, coma, un baudio, coma, 2 baudios")?;
                return Ok(());

}

#[test]
fn si_accepted_with_prefixes() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">Ql</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Rl</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">YL</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ZL</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Eℓ</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Pℓ</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Tt</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Gt</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">MDa</mi><mo>,</mo><mn>2</mn><mi intent=":unit">kDa</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">dNp</mi><mo>,</mo><mn>2</mn><mi intent=":unit">cNp</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">hu</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dau</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">meV</mi><mo>,</mo><mn>2</mn><mi intent=":unit">µeV</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">nrad</mi><mo>,</mo><mn>2</mn><mi intent=":unit">prad</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">fsr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">asr</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Ga</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Ma</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">zas</mi><mo>,</mo><mn>2</mn><mi intent=":unit">yas</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">kb</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Mb</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">GB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">TB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">TBd</mi><mo>,</mo><mn>2</mn><mi intent=":unit">EBd</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un quettalitro, coma; 2 ronnalitros, coma; un yottalitro, coma; 2 zettalitros, coma, un exalitro, coma; 2 petalitros, coma; una teratonelada, coma; 2 gigatoneladas, coma; un megadalton, coma; 2 kilodaltons, coma; un decinéper, coma; 2 centinéperes, coma; una hectounidad de masa atómica; coma; 2 decaunidades de masa atómica; coma; un milielectronvoltio, coma; 2 microelectronvoltios, coma; un nanoradián, coma; 2 picoradianes, coma; un femtoestereorradián, coma; 2 attoestereorradianes, coma, un gigaaño, coma, 2 megaaños, coma; un zeptosegundo de arco, coma; 2 yoctosegundos de arco, coma, un kilobit, coma, 2 megabits, coma, un gigabyte, coma, 2 terabytes, coma; un terabaudio, coma; 2 exabaudios")?;
                return Ok(());

}

#[test]
fn without_prefix_time() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">″</mi><mo>,</mo><mn>2</mn><mi intent=":unit">″</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">&quot;</mi><mo>,</mo><mn>2</mn><mi intent=":unit">&quot;</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">′</mi><mo>,</mo><mn>2</mn><mi intent=":unit">′</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">'</mi><mo>,</mo><mn>2</mn><mi intent=":unit">'</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">min</mi><mo>,</mo><mn>2</mn><mi intent=":unit">min</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">h</mi><mo>,</mo><mn>2</mn><mi intent=":unit">h</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">hr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">hr</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">Hr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Hr</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">d</mi><mo>,</mo><mn>2</mn><mi intent=":unit">d</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">dy</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dy</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">w</mi><mo>,</mo><mn>2</mn><mi intent=":unit">w</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">wk</mi><mo>,</mo><mn>2</mn><mi intent=":unit">wk</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">y</mi><mo>,</mo><mn>2</mn><mi intent=":unit">y</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">yr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">yr</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un segundo, coma, 2 segundos, coma, un segundo, coma, 2 segundos, coma, un minuto, coma, 2 minutos, coma, un minuto, coma, 2 minutos, coma, un minuto, coma, 2 minutos, coma, una hora, coma, 2 horas, coma, una hora, coma, 2 horas, coma, una hora, coma, 2 horas, coma, un día, coma, 2 días, coma, un día, coma, 2 días, coma, una semana, coma, 2 semanas, coma, una semana, coma, 2 semanas, coma, un año, coma, 2 años, coma, un año, coma, 2 años")?;
                return Ok(());

}

#[test]
fn without_prefix_angles() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">°</mi><mo>,</mo><mn>2</mn><mi intent=":unit">°</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">deg</mi><mo>,</mo><mn>2</mn><mi intent=":unit">deg</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">arcmin</mi><mo>,</mo><mn>2</mn><mi intent=":unit">arcmin</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">amin</mi><mo>,</mo><mn>2</mn><mi intent=":unit">amin</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">am</mi><mo>,</mo><mn>2</mn><mi intent=":unit">am</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">MOA</mi><mo>,</mo><mn>2</mn><mi intent=":unit">MOA</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">arcsec</mi><mo>,</mo><mn>2</mn><mi intent=":unit">arcsec</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">asec</mi><mo>,</mo><mn>2</mn><mi intent=":unit">asec</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un grado, coma, 2 grados, coma, un grado, coma, 2 grados, coma; un minuto de arco, coma; 2 minutos de arco, coma; un minuto de arco, coma; 2 minutos de arco, coma; un minuto de arco, coma; 2 minutos de arco, coma; un minuto de arco, coma; 2 minutos de arco, coma; un segundo de arco, coma; 2 segundos de arco, coma; un segundo de arco, coma; 2 segundos de arco")?;
                return Ok(());

}

#[test]
fn without_prefix_distance() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">au</mi><mo>,</mo><mn>2</mn><mi intent=":unit">au</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">ltyr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ltyr</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">pc</mi><mo>,</mo><mn>2</mn><mi intent=":unit">pc</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Å</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Å</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Å</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Å</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">fm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">fm</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "una unidad astronómica, coma; 2 unidades astronómicas, coma, un año luz, coma, 2 años luz, coma, un parsec, coma, 2 parsecs, coma, un ángstrom, coma, 2 ángstroms, coma, un ángstrom, coma, 2 ángstroms, coma, un femtómetro, coma, 2 femtómetros")?;
                return Ok(());

}

#[test]
fn unit_names_and_unit_characters() -> Result<()> {
    // fm es femtómetro (nombre del SI, como ㎙); ㎚ ㏃ ㏉ con el mismo nombre que la unidad escrita
    let cases = [
        (r#"<math><mn>2</mn><mo>&#x2062;</mo><mi intent=":unit">fm</mi></math>"#, "2 femtómetros"),
        (r#"<math><mi>㎚</mi></math>"#, "nanómetros"),
        (r#"<math><mi>㏃</mi></math>"#, "becquereles"),
        (r#"<math><mi>㏉</mi></math>"#, "grays"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn without_prefix_other() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">ha</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ha</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">dB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">atm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">atm</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">amu</mi><mo>,</mo><mn>2</mn><mi intent=":unit">amu</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">bar</mi><mo>,</mo><mn>2</mn><mi intent=":unit">bar</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">cal</mi><mo>,</mo><mn>2</mn><mi intent=":unit">cal</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Ci</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Ci</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">grad</mi><mo>,</mo><mn>2</mn><mi intent=":unit">grad</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">M</mi><mo>,</mo><mn>2</mn><mi intent=":unit">M</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">R</mi><mo>,</mo><mn>2</mn><mi intent=":unit">R</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">rpm</mi><mo>,</mo><mn>2</mn><mi intent=":unit">rpm</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">fl dr</mi><mo>,</mo><mn>2</mn><mi intent=":unit">fl dr</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">℧</mi><mo>,</mo><mn>2</mn><mi intent=":unit">℧</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">dyn</mi><mo>,</mo><mn>2</mn><mi intent=":unit">dyn</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">erg</mi><mo>,</mo><mn>2</mn><mi intent=":unit">erg</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "una hectárea, coma, 2 hectáreas, coma, un decibelio, coma, 2 decibelios, coma, una atmósfera, coma, 2 atmósferas, coma; una unidad de masa atómica, coma; 2 unidades de masa atómica, coma, un bar, coma, 2 bares, coma, una caloría, coma, 2 calorías, coma, un curio, coma, 2 curios, coma, un gradián, coma, 2 gradianes, coma, un molar, coma, 2 molares, coma, un roentgen, coma, 2 roentgens, coma; una revolución por minuto, coma; 2 revoluciones por minuto, coma; una dracma líquida, coma; 2 dracmas líquidas, coma, un mho, coma, 2 mhos, coma, una dina, coma, 2 dinas, coma, un ergio, coma, 2 ergios")?;
                return Ok(());

}

#[test]
fn without_prefix_powers_of_2() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi intent=":unit">Kib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Kib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Mib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Mib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Gib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Gib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Tib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Tib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Pib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Pib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Eib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Eib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">Zib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Zib</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">Yib</mi><mo>,</mo><mn>2</mn><mi intent=":unit">Yib</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">KiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">KiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">MiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">MiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">GiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">GiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">TiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">TiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">PiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">PiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">EiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">EiB</mi><mo>,</mo>
        <mn>1</mn><mi intent=":unit">ZiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">ZiB</mi><mo>,</mo> 
        <mn>1</mn><mi intent=":unit">YiB</mi><mo>,</mo><mn>2</mn><mi intent=":unit">YiB</mi>
    </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un kibibit, coma, 2 kibibits, coma, un mebibit, coma, 2 mebibits, coma, un gibibit, coma, 2 gibibits, coma, un tebibit, coma, 2 tebibits, coma, un pebibit, coma, 2 pebibits, coma, un exbibit, coma, 2 exbibits, coma, un zebibit, coma, 2 zebibits, coma, un yobibit, coma, 2 yobibits, coma, un kibibyte, coma, 2 kibibytes, coma, un mebibyte, coma, 2 mebibytes, coma, un gibibyte, coma, 2 gibibytes, coma, un tebibyte, coma, 2 tebibytes, coma, un pebibyte, coma, 2 pebibytes, coma, un exbibyte, coma, 2 exbibytes, coma, un zebibyte, coma, 2 zebibytes, coma, un yobibyte, coma, 2 yobibytes")?;
                return Ok(());

}


#[test]
fn si_other_numbers() -> Result<()> {
    let expr = r#"<math><mn>1,0</mn><mi intent=":unit">l</mi><mo>,</mo>
                            <mn>2,0</mn><mo>&#xA0;</mo><mi intent=":unit">m</mi><mo>,</mo>
                            <mi>x</mi><mo>&#xA0;</mo><mi intent=":unit">ms</mi><mo>,</mo>
                            <mi>y</mi><mi intent=":unit">µs</mi><mo>,</mo>
                            <mi intent=":unit">dag</mi><mo>,</mo>
                            <mn>1235</mn><mi intent=":unit">daN</mi><mo>,</mo>
                            <mn>2,5</mn><mi intent=":unit">&#xB5;sec</mi><mo>,</mo>
                            <mn>32,34</mn><mi intent=":unit">mol</mi></math>"#;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], expr,
            "1 coma 0 l, coma, 2 coma 0 m, coma; x milisegundos, coma; y microsegundos, coma, decagramo coma; 1235 decanewtons, coma; 2 coma 5 microsegundos, coma; 32 coma 34 moles")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
            "1 coma 0 litro, coma, 2 coma 0 metros, coma; x milisegundos, coma; y microsegundos, coma, decagramo coma; 1235 decanewtons, coma; 2 coma 5 microsegundos, coma; 32 coma 34 moles")?;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "1 coma 0 litro, coma, 2 coma 0 metros, coma; x milisegundos, coma; y microsegundos, coma, decagramo coma; 1235 decanewtons, coma; 2 coma 5 microsegundos, coma; 32 coma 34 moles")?;
                    return Ok(());

}


#[test]
fn test_mtext_inference() -> Result<()> {
    let expr = r#"<math><mo>[</mo>
                <mn>1</mn><mtext>t</mtext><mo>,</mo>
                <mn>2</mn><mtext>PA</mtext><mo>,</mo>
                <mn>3</mn><mtext>Pa</mtext><mo>,</mo>
                <mn>4,5</mn><mtext>mT</mtext>
            <mo>]</mo></math>"#;
    test("es", "SimpleSpeak", expr, 
        "abrir corchetes; una tonelada, coma; 2 petaamperios, coma, 3 pascales, coma; 4 coma 5 militeslas; cerrar corchetes")?;
                return Ok(());

}

    #[test]
    fn infer_unit() -> Result<()> {
        let expr = r#"<math>
            <mn>3</mn><mi mathvariant="normal">m</mi><mo>,</mo>
            <mn>1</mn><mi>km</mi><mo>,</mo>
            <mn>3</mn><mtext>m</mtext><mo>,</mo>
            <mfrac><mn>3</mn><mn>10</mn></mfrac><mi mathvariant="normal">F</mi><mo>,</mo>
            <msub><mi>m</mi><mi>min</mi></msub>
            </math>"#;
        test("es", "SimpleSpeak", expr, 
            "3 metros, coma, un kilómetro, coma, 3 metros, coma; 3 décimos faradios, coma; m sub min fin de sub")?;
            return Ok(());

    }

// Tests propios del español (no existen en inglés)
#[test]
fn metro() -> Result<()> {
    // this is a special case in Spanish
    let expr = r#"<math>
                <mn>1</mn><mi intent=":unit">m</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">m</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">Gm</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">Gm</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">Mm</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">Mm</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">km</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">km</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">hm</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">hm</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">dam</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">dam</mi><mo>,</mo>
                <mn>1</mn><mi intent=":unit">mm</mi><mo>,</mo>
                <mn>2</mn><mi intent=":unit">mm</mi>
            </math>"#;
    test("es", "SimpleSpeak", expr, 
        "un metro, coma, 2 metros, coma, un gigámetro, coma, 2 gigámetros, coma, un megámetro, coma, 2 megámetros, coma, un kilómetro, coma, 2 kilómetros, coma, un hectómetro, coma, 2 hectómetros, coma, un decámetro, coma, 2 decámetros, coma, un milímetro, coma, 2 milímetros")?;
                return Ok(());

}

// pruebas propias del español: plurales de monedas y unidades
#[test]
fn currency_plural() -> Result<()> {
    test("es", "SimpleSpeak", "<math><mo>$</mo><mn>1</mn></math>", "un peso")?;
    test("es", "SimpleSpeak", "<math><mo>$</mo><mn>3</mn></math>", "3 pesos")?;
    test("es", "SimpleSpeak", "<math><mi>US$</mi><mn>3</mn></math>", "3 dólares")?;
    test("es", "SimpleSpeak", "<math><mo>€</mo><mn>20</mn></math>", "20 euros")?;
    test("es", "SimpleSpeak", "<math><mo>₡</mo><mn>5</mn></math>", "5 colones")?;
    // número y moneda en un solo mn (#991): "1" también es "un"
    test("es", "SimpleSpeak", "<math><mn>1 €</mn></math>", "un euro")?;
    test("es", "SimpleSpeak", "<math><mn>1 £</mn></math>", "una libra")?;
    test("es", "SimpleSpeak", "<math><mn>200 €</mn></math>", "200 euros")?;
    return Ok(());
}

/// Variable coefficient with prefix/postfix currency uses the plural currency word.
#[test]
fn currency_variable_amount_is_plural() -> Result<()> {
    test("es", "SimpleSpeak", "<math><mo>$</mo><mi>x</mi></math>", "x pesos")?;
    test("es", "SimpleSpeak", "<math><mi>x</mi><mo>€</mo></math>", "x euros")?;
    return Ok(());
}

#[test]
fn radian_singular_plural() -> Result<()> {
    test("es", "SimpleSpeak", r#"<math><mn>1</mn><mi intent=":unit">rad</mi></math>"#, "un radián")?;
    test("es", "SimpleSpeak", r#"<math><mn>3</mn><mi intent=":unit">rad</mi></math>"#, "3 radianes")?;
    return Ok(());
}

#[test]
fn degrees_celsius_and_angles_cmu() -> Result<()> {
    // CMU 2024, apéndice 1 y 11.5: {}^{\circ}C, y minutos y segundos tras los grados
    let cases = [
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant=\"normal\">C</mi></math>", "un grado Celsius"),
        ("<math><mn>25</mn><mspace width=\"0.167em\"></mspace><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant=\"normal\">C</mi></math>", "25 grados Celsius"),
        ("<math><mn>25</mn><mspace width=\"0.167em\"></mspace><mrow intent=\":unit\"><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant=\"normal\">C</mi></mrow></math>", "25 grados Celsius"),
        ("<math><mn>98</mn><mspace width=\"0.167em\"></mspace><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant=\"normal\">F</mi></math>", "98 grados Fahrenheit"),
        ("<math><msup><mn>37</mn><mo>∘</mo></msup><mspace width=\"0.167em\"></mspace><msup><mn>22</mn><mo>′</mo></msup><mspace width=\"0.167em\"></mspace><msup><mn>49</mn><mrow><mo>′</mo><mo>′</mo></mrow></msup></math>", "37 grados, 22 minutos, 49 segundos"),
        ("<math><msup><mn>1</mn><mo>°</mo></msup><msup><mn>1</mn><mo>′</mo></msup><msup><mn>1</mn><mo>″</mo></msup></math>", "un grado, un minuto, un segundo"),
        ("<math><msup><mi>f</mi><mo>′</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>", "f prima, de x"),
        ("<math><msup><mi>x</mi><mo>″</mo></msup></math>", "x segunda"),
        ("<math><msup><mn>5</mn><mo>′</mo></msup></math>", "5 prima"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn units_and_currencies_common_in_spanish() -> Result<()> {
    // unidades y monedas de uso corriente en español que no están en inglés
    let cases = [
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kWh</mi></math>", "un kilovatio hora"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kWh</mi></math>", "10 kilovatios hora"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kcal</mi></math>", "10 kilocalorías"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">mAh</mi></math>", "10 miliamperios hora"),
        ("<math><mn>760</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">mmHg</mi></math>", "760 milímetros de mercurio"),
        ("<math><mn>32</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">psi</mi></math>", "32 libras por pulgada cuadrada"),
        ("<math><mn>1013</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">mbar</mi></math>", "1013 milibares"),
        ("<math><mn>5</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">cc</mi></math>", "5 centímetros cúbicos"),
        ("<math><mn>20</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kn</mi></math>", "20 nudos"),
        ("<math><mn>90</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">CV</mi></math>", "90 caballos de vapor"),
        ("<math><mn>400</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">ppm</mi></math>", "400 partes por millón"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kgf</mi></math>", "10 kilogramos fuerza"),
        ("<math><mn>100</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">Mbps</mi></math>", "100 megabits por segundo"),
        ("<math><mn>3</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">yd</mi></math>", "3 yardas"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">KB</mi></math>", "10 kilobytes"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">bps</mi></math>", "10 bits por segundo"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">MBps</mi></math>", "10 megabytes por segundo"),
        ("<math><mn>300</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">dpi</mi></math>", "300 puntos por pulgada"),
        ("<math><mn>300</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">ppp</mi></math>", "300 puntos por pulgada"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">px</mi></math>", "un píxel"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">px</mi></math>", "10 píxeles"),
        ("<math><mn>60</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">fps</mi></math>", "60 fotogramas por segundo"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">GFLOPS</mi></math>", "10 gigaflops"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">dBm</mi></math>", "10 decibelios milivatio"),
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">°K</mi></math>", "10 grados kelvin"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">ua</mi></math>", "una unidad astronómica"),
        ("<math><mi mathvariant=\"normal\">R$</mi><mn>150</mn></math>", "150 reales"),
        ("<math><mi mathvariant=\"normal\">¥</mi><mn>3</mn></math>", "3 yenes"),
        ("<math><mi mathvariant=\"normal\">₲</mi><mn>3</mn></math>", "3 guaraníes"),
        ("<math><mi mathvariant=\"normal\">₿</mi><mn>3</mn></math>", "3 bitcoines"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn unit_gender_exceptions() -> Result<()> {
    // "1" con el género de la unidad: excepciones a la regla de la última letra
    let cases = [
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">T</mi></math>", "un tesla"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">Wh</mi></math>", "un vatio hora"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">Ah</mi></math>", "un amperio hora"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">kgf</mi></math>", "un kilogramo fuerza"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">hp</mi></math>", "un caballo de fuerza"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">ppp</mi></math>", "un punto por pulgada"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">oz t</mi></math>", "una onza troy"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">lb t</mi></math>", "una libra troy"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">mpg</mi></math>", "una milla por galón"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn per_and_silent_dot_between_units() -> Result<()> {
    // "/" y "∕" entre unidades se leen "por"; "·" y "⋅" entre unidades no se leen
    let cases = [
        ("<math><mn>10</mn><mspace width=\"0.167em\"></mspace><mrow><mi mathvariant=\"normal\">m</mi><mo>/</mo><mi mathvariant=\"normal\">s</mi></mrow></math>", "10 metros por segundo"),
        ("<math><mn>90</mn><mspace width=\"0.167em\"></mspace><mrow><mi mathvariant=\"normal\">km</mi><mo>/</mo><mi mathvariant=\"normal\">h</mi></mrow></math>", "90 kilómetros por hora"),
        ("<math><mn>9</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">m</mi><mo>∕</mo><mi mathvariant=\"normal\">s</mi></math>", "9 metros por segundo"),
        // CompoundUnitPlural first: pluralize the first factor only (“newtons metro”).
        ("<math><mn>5</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">N</mi><mo>·</mo><mi mathvariant=\"normal\">m</mi></math>", "5 newtons metro"),
        ("<math><mn>5</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">N</mi><mo>⋅</mo><mi mathvariant=\"normal\">m</mi></math>", "5 newtons metro"),
        ("<math><mn>2</mn><mo>·</mo><mn>5</mn></math>", "2 por 5"),
        ("<math><mi>a</mi><mo>/</mo><mi>b</mi></math>", "a dividido por b"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn more_currencies() -> Result<()> {
    // nombres del Libro de estilo interinstitucional de la UE (anexo A5) y monedas antiguas
    let cases = [
        ("֏", "un dram", "3 drams"), ("؋", "un afgani", "3 afganis"), ("৳", "un taka", "3 takas"),
        ("฿", "un baht", "3 bahts"), ("៛", "un riel", "3 rieles"), ("₦", "un naira", "3 nairas"),
        ("₫", "un dong", "3 dongs"), ("₭", "un kip", "3 kips"), ("₮", "un tugrik", "3 tugriks"),
        ("₵", "un cedi", "3 cedis"), ("₸", "un tenge", "3 tenges"), ("₼", "un manat", "3 manats"),
        ("₾", "un lari", "3 laris"), ("⃀", "un som", "3 soms"), ("﷼", "un rial", "3 riales"),
        ("₧", "una peseta", "3 pesetas"), ("₣", "un franco", "3 francos"), ("₢", "un cruzeiro", "3 cruzeiros"),
        ("₳", "un austral", "3 australes"), ("₯", "una dracma", "3 dracmas"), ("₠", "un ecu", "3 ecus"),
        ("₰", "un pfennig", "3 pfennigs"), ("₶", "una libra tornesa", "3 libras tornesas"),
        ("₷", "un spesmilo", "3 spesmilos"), ("₻", "un marco nórdico", "3 marcos nórdicos"),
    ];
    for (sym, one, three) in cases {
        test("es", "ClearSpeak", &format!("<math><mn>1</mn><mi>{sym}</mi></math>"), one)?;
        test("es", "SimpleSpeak", &format!("<math><mi>{sym}</mi><mn>3</mn></math>"), three)?;
        test("es", "ClearSpeak", &format!("<math><mn>3</mn><mo>{sym}</mo></math>"), three)?;
    }
    test("es", "ClearSpeak", "<math><mn>1000000</mn><mi>₧</mi></math>", "1000000 de pesetas")?;
    return Ok(());
}

#[test]
fn currency_after_amount() -> Result<()> {
    // símbolo después de la cantidad (España): "1 €" con el mismo "un"/"una" que "€ 1"; rublo y grivna;
    // millones exactos con "de" (NVDA dice "un millón de dólares")
    let cases = [
        ("<math><mn>1</mn><mo>€</mo></math>", "un euro"),
        ("<math><mn>1</mn><mo>£</mo></math>", "una libra"),
        ("<math><mn>2</mn><mo>£</mo></math>", "2 libras"),
        ("<math><mn>1,5</mn><mo>€</mo></math>", "1 coma 5 euros"),
        ("<math><mn>1</mn><mi>₲</mi></math>", "un guaraní"),
        ("<math><mn>3</mn><mi>₲</mi></math>", "3 guaraníes"),
        ("<math><mn>1</mn><mi>R$</mi></math>", "un real"),
        ("<math><mi>₽</mi><mn>1</mn></math>", "un rublo"),
        ("<math><mn>2</mn><mi>₽</mi></math>", "2 rublos"),
        ("<math><mn>1</mn><mi>₴</mi></math>", "una grivna"),
        ("<math><mi>₴</mi><mn>2</mn></math>", "2 grivnas"),
        ("<math><mo>$</mo><mn>1000000</mn></math>", "1000000 de pesos"),
        ("<math><mo>$</mo><mn>3 000 000</mn></math>", "3000000 de pesos"),
        ("<math><mn>1 000 000</mn><mo>€</mo></math>", "1000000 de euros"),
        ("<math><mo>$</mo><mn>1 500 000</mn></math>", "1500000 pesos"),
        ("<math><mo>$</mo><mn>1 000 000,50</mn></math>", "1000000 coma 50 pesos"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn units_with_exact_millions() -> Result<()> {
    // millones exactos llevan "de": NVDA dice "un millón de metros"
    let cases = [
        ("<math><mn>1000000</mn><mi intent=\":unit\">m</mi></math>", "1000000 de metros"),
        ("<math><mn>2 000 000</mn><mspace width=\"0.167em\"></mspace><mi mathvariant=\"normal\">km</mi></math>", "2000000 de kilómetros"),
        ("<math><mn>1000000</mn><msup><mi intent=\":unit\">m</mi><mn>2</mn></msup></math>", "1000000 de metros cuadrados"),
        ("<math><mn>1000000</mn><mrow><mi mathvariant=\"normal\">m</mi><mo>/</mo><mi mathvariant=\"normal\">s</mi></mrow></math>", "1000000 de metros por segundo"),
        ("<math><mn>1500000</mn><mi intent=\":unit\">m</mi></math>", "1500000 metros"),
        ("<math><mn>1000000,5</mn><mi intent=\":unit\">m</mi></math>", "1000000 coma 5 metros"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn unknown_unit_is_spoken() -> Result<()> {
    // una unidad que no está en las tablas se dice tal cual (antes se perdía)
    let cases = [
        ("<math><mn>10</mn><mi intent=\":unit\">zz</mi></math>", "10 zzs"),
        ("<math><mn>1</mn><mi intent=\":unit\">zz</mi></math>", "un zz"),
        ("<math><mn>3</mn><mi intent=\":unit\">bar</mi></math>", "3 bares"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn currency_per_unit() -> Result<()> {
    // precio por unidad, también como fracción y con el símbolo después de la cantidad (copiado de en)
    let cases = [
        ("<math><mfrac><mrow><mi>€</mi><mn>5</mn></mrow><mi mathvariant=\"normal\">l</mi></mfrac></math>", "5 euros por litro"),
        ("<math><mn>5</mn><mfrac><mi>€</mi><mi mathvariant=\"normal\">l</mi></mfrac></math>", "5 euros por litro"),
        ("<math><mrow><mi>€</mi><mn>5</mn><mo>/</mo><mi mathvariant=\"normal\">l</mi></mrow></math>", "5 euros por litro"),
        ("<math><mrow><mi>€</mi><mn>1</mn><mo>/</mo><mi mathvariant=\"normal\">l</mi></mrow></math>", "un euro por litro"),
        ("<math><mrow><mn>5</mn><mi>€</mi><mo>/</mo><mi mathvariant=\"normal\">l</mi></mrow></math>", "5 euros por litro"),
        ("<math><mfrac><mrow><mn>5</mn><mi>€</mi></mrow><mi mathvariant=\"normal\">kg</mi></mfrac></math>", "5 euros por kilogramo"),
        ("<math><mo>$</mo><mn>5</mn><mo>/</mo><mi>gal</mi></math>", "5 pesos por galón"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn greek_mu_micro_prefix() -> Result<()> {
    // μ (U+03BC) como prefijo micro, igual que µ (U+00B5)
    let cases = [
        ("<math><mn>10</mn><mi mathvariant=\"normal\">μm</mi></math>", "10 micrómetros"),
        ("<math><mn>10</mn><mi mathvariant=\"normal\">µm</mi></math>", "10 micrómetros"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">μs</mi></math>", "5 microsegundos"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">μg</mi></math>", "un microgramo"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn unit_negative_power() -> Result<()> {
    // exponente negativo detrás de otra unidad: "por" (folleto SI del CEM, tabla 6)
    let cases = [
        ("<math><mn>10</mn><mi mathvariant=\"normal\">m</mi><msup><mi mathvariant=\"normal\">s</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>",
            "10 metros por segundo"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">m</mi><msup><mi mathvariant=\"normal\">s</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>",
            "un metro por segundo"),
        ("<math><mn>9,8</mn><mi mathvariant=\"normal\">m</mi><msup><mi mathvariant=\"normal\">s</mi><mrow><mo>-</mo><mn>2</mn></mrow></msup></math>",
            "9 coma 8 metros por segundo cuadrado"),
        ("<math><mn>3</mn><mi mathvariant=\"normal\">kg</mi><msup><mi mathvariant=\"normal\">m</mi><mrow><mo>-</mo><mn>3</mn></mrow></msup></math>",
            "3 kilogramos por metro cúbico"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">W</mi><msup><mi mathvariant=\"normal\">m</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup><msup><mi mathvariant=\"normal\">K</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>",
            "5 vatios por metro kelvin"),
        // sin unidad delante, se lee el exponente
        ("<math><mn>10</mn><msup><mi mathvariant=\"normal\">s</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>",
            "10 segundos elevado a menos 1"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn unit_denominator_in_parens() -> Result<()> {
    // con los paréntesis callados (main), el denominador entre paréntesis va en singular, como km/h
    let cases = [
        ("<math><mn>5</mn><mi mathvariant=\"normal\">J</mi><mo>/</mo><mo>(</mo><mi mathvariant=\"normal\">kg</mi><mo>·</mo><mi mathvariant=\"normal\">K</mi><mo>)</mo></math>",
            "5, julios por, kilogramo kelvin"),
        ("<math><mn>10</mn><mi mathvariant=\"normal\">km</mi><mo>/</mo><mi mathvariant=\"normal\">h</mi></math>",
            "10 kilómetros por hora"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn one_degree() -> Result<()> {
    // "un grado", "un grado Celsius": el 1 no ve una unidad en ° ni en °C con superíndice previo
    let cases = [
        ("<math><mn>1</mn><mo>°</mo></math>", "un grado"),
        ("<math><mn>1</mn><mo>°</mo><mi mathvariant=\"normal\">C</mi></math>", "un grado Celsius"),
        ("<math><mn>1</mn><mo>℉</mo></math>", "un grado Fahrenheit"),
        ("<math><mn>25</mn><mo>℃</mo></math>", "25 grados Celsius"),
        ("<math><mn>1</mn><mspace width=\"0.167em\"></mspace><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant=\"normal\">C</mi></math>", "un grado Celsius"),
        ("<math><mn>1</mn><mo>°</mo><mn>30</mn><mo>′</mo></math>", "un grado, 30 minutos"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn extra_units() -> Result<()> {
    // tex y barn aceptan prefijos; gon, dioptría, quilate y vuelta no; plural con concordancia
    let cases = [
        ("<math><mn>5</mn><mi mathvariant=\"normal\">tex</mi></math>", "5 tex"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">tex</mi></math>", "un tex"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">ktex</mi></math>", "5 kilotex"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">barn</mi></math>", "5 barns"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">mbarn</mi></math>", "5 milibarns"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">gon</mi></math>", "5 gones"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">gon</mi></math>", "un gon"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">dioptría</mi></math>", "5 dioptrías"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">dioptría</mi></math>", "una dioptría"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">quilate</mi></math>", "5 quilates"),
        ("<math><mn>1</mn><mi mathvariant=\"normal\">vuelta</mi></math>", "una vuelta"),
        ("<math><mn>5</mn><mi mathvariant=\"normal\">vuelta</mi></math>", "5 vueltas"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn am_pm() -> Result<()> {
    // ㏂ y ㏘ (#1085)
    test("es", "SimpleSpeak", "<math><mn>5</mn><mi>㏂</mi></math>", "5 a. m.")?;
    test("es", "SimpleSpeak", "<math><mn>5</mn><mi>㏘</mi></math>", "5 p. m.")?;
    return Ok(());
}

#[test]
fn unit_after_power_of_ten() -> Result<()> {
    // notación científica: la unidad va justo después de la potencia de diez (#391)
    test("es", "ClearSpeak", r#"<math><mn>3</mn><mo>×</mo><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">g</mi></math>"#, "3 por 10 a la sexta potencia, gramos")?;
    test("es", "ClearSpeak", r#"<math><mn>2</mn><mo>×</mo><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup><mi mathvariant="normal">m</mi></math>"#, "2 por 10 elevado a menos 3, metros")?;
    test("es", "ClearSpeak", r#"<math><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">kg</mi></math>"#, "10 a la sexta potencia, kilogramos")?;
    test("es", "SimpleSpeak", r#"<math><mn>3</mn><mo>×</mo><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">g</mi></math>"#, "3 por 10 a la sexta gramos")?;
    return Ok(());
}

#[test]
fn unit_without_number_and_compound_units() -> Result<()> {
    // sin número la unidad va en singular (m, m/s); en una unidad compuesta solo el primer factor va en plural
    let m = r#"<mi intent=":unit" mathvariant="normal">m</mi>"#;
    let s = r#"<mi intent=":unit" mathvariant="normal">s</mi>"#;
    let kg = r#"<mi intent=":unit" mathvariant="normal">kg</mi>"#;
    let farad = r#"<mi intent=":unit" mathvariant="normal">F</mi>"#;
    let cases = [
        (format!("<math>{m}</math>"), "metro"),
        (format!("<math>{m}<mo>/</mo>{s}</math>"), "metro por segundo"),
        (format!("<math>{kg}<mo>⋅</mo>{m}<mo>/</mo>{s}</math>"), "kilogramo metro por segundo"),
        (format!("<math><mi>x</mi><mo>\u{2062}</mo>{m}</math>"), "x metros"),
        (format!("<math><mn>5</mn><mo>\u{2062}</mo>{kg}<mo>⋅</mo>{m}<mo>/</mo>{s}</math>"), "5, kilogramos metro por segundo"),
        (format!("<math><mn>23</mn><mo>\u{2062}</mo>{m}<mo intent=\"_por\">\u{2063}</mo><msup>{s}<mn>2</mn></msup></math>"), "23 metros, por segundo cuadrado"),
        (format!("<math><mfrac><mn>3</mn><mn>10</mn></mfrac><mo>\u{2062}</mo>{farad}</math>"), "3 décimos faradios"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", &expr, speech)?;
        test("es", "SimpleSpeak", &expr, speech)?;
    }
    return Ok(());
}

#[test]
fn unit_squared_and_cubed() -> Result<()> {
    // nombres del SI: metro cuadrado, metro cúbico, metro por segundo cuadrado; concuerda en género y número
    let cases = [
        (r#"<math><mn>25</mn><mo>&#x2062;</mo><msup><mi intent=":unit">m</mi><mn>2</mn></msup></math>"#, "25 metros cuadrados"),
        (r#"<math><mn>1</mn><mo>&#x2062;</mo><msup><mi intent=":unit">m</mi><mn>2</mn></msup></math>"#, "un metro cuadrado"),
        (r#"<math><msup><mi intent=":unit">m</mi><mn>2</mn></msup></math>"#, "metro cuadrado"),
        (r#"<math><mn>8</mn><mo>&#x2062;</mo><msup><mi intent=":unit">cm</mi><mn>3</mn></msup></math>"#, "8 centímetros cúbicos"),
        (r#"<math><mn>1</mn><mo>&#x2062;</mo><msup><mi intent=":unit">mi</mi><mn>2</mn></msup></math>"#, "una milla cuadrada"),
        (r#"<math><mn>3</mn><mo>&#x2062;</mo><msup><mi intent=":unit">mi</mi><mn>2</mn></msup></math>"#, "3 millas cuadradas"),
        (r#"<math><mn>2</mn><mo>&#x2062;</mo><msup><mi intent=":unit">in</mi><mn>3</mn></msup></math>"#, "2 pulgadas cúbicas"),
        (r#"<math><mn>5</mn><mo>&#x2062;</mo><mi intent=":unit">kg</mi><mo>⋅</mo><msup><mi intent=":unit">m</mi><mn>2</mn></msup></math>"#, "5, kilogramos metro cuadrado"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    // exponente 4 o más: potencia genérica
    test("es", "ClearSpeak", r#"<math><mn>5</mn><mo>&#x2062;</mo><msup><mi intent=":unit">m</mi><mn>4</mn></msup></math>"#, "5 metros a la cuarta potencia")?;
    return Ok(());
}

#[test]
fn currency_without_number_and_unit_characters() -> Result<()> {
    // la moneda sin cantidad va en singular, como las unidades; ㎨ y ㎯ dicen lo mismo que m/s² y rad/s²
    let cases = [
        ("<math><mo>$</mo></math>", "peso"),
        ("<math><mo>€</mo></math>", "euro"),
        ("<math><mo>$</mo><mn>5</mn></math>", "5 pesos"),
        ("<math><mi>x</mi><mo>&#x2062;</mo><mo>$</mo></math>", "x pesos"),
        ("<math><mi>㎨</mi></math>", "metros por segundo cuadrado"),
        ("<math><mi>㎯</mi></math>", "radianes por segundo cuadrado"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}
