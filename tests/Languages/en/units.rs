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
    test("en", "SimpleSpeak", expr, 
        "quetta-grams, comma, \
                ronna-grams, comma, \
                yotta-grams, comma, \
                zetta-grams, comma, \
                exa-grams, comma, \
                peta-grams, comma, \
                tera-grams, comma, \
                giga-grams, comma, \
                mega-grams, comma, \
                kilo-grams, comma, \
                hecto-grams, comma, \
                deka-grams, comma, \
                deci-grams, comma, \
                centi-grams, comma, \
                milli-grams, comma, \
                micro-grams, comma, \
                nano-grams, comma, \
                pico-grams, comma, \
                femto-grams, comma, \
                atto-grams, comma, \
                zepto-grams, comma, \
                yocto-grams, comma, \
                ronto-grams, comma, \
                quecto-grams")?;
                return Ok(());

}

#[test]
fn compatibility_unit_chars() -> Result<()> {
  // "㎡", "㎏", "㎨"... marked as a unit are read like "m²", "kg", "m/s²" (with the plural only when needed)
  test("en", "SimpleSpeak", "<math><mn>25</mn><mi intent=':unit'>㎡</mi></math>", "25 metres squared")?;
  test("en", "SimpleSpeak", "<math><mn>1</mn><mi intent=':unit'>㎡</mi></math>", "1 metre squared")?;
  test("en", "SimpleSpeak", "<math><mn>3</mn><mi intent=':unit'>㎏</mi></math>", "3 kilo-grams")?;
  test("en", "SimpleSpeak", "<math><mn>3</mn><mtext intent=':unit'>㎧</mtext></math>", "3 metres per second")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 amp, comma, 2 amps, comma, \
                1 candela, comma; 2 candelas, comma, \
                1 kelvin, comma, 2 kelvins, comma, \
                1 kelvin, comma, 2 kelvins, comma, \
                1 gram, comma, 2 grams, comma, \
                1 metre, comma, 2 metres, comma, \
                1 mole, comma, 2 moles, comma, \
                1 second, comma, 2 seconds, comma, \
                1 second, comma, 2 seconds, comma, \
                1 second, comma, 2 seconds, comma, \
                1 second, comma, 2 seconds")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 quetta-amp, comma; 2 ronna-amps, comma; \
                1 yotta-candela, comma; 2 zetta-candelas, comma; \
                1 exa-kelvin, comma; 2 peta-kelvins, comma; \
                1 tera-kelvin, comma; 2 giga-kelvins, comma; \
                1 mega-gram, comma; 2 kilo-grams, comma; \
                1 hecto-metre, comma; 2 deka-metres, comma; \
                1 deci-mole, comma; 2 centi-moles, comma; \
                1 milli-second, comma; 2 micro-seconds, comma; \
                1 nano-second, comma; 2 pico-seconds")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 becquerel, comma; 2 becquerels, comma, \
                1 coulomb, comma; 2 coulombs, comma; \
                1 degree celsius, comma; 2 degrees celsius, comma; \
                1 degree celsius, comma; 2 degrees celsius, comma, \
                1 farad, comma, 2 farads, comma, \
                1 gray, comma, 2 grays, comma, \
                1 henry, comma, 2 henries, comma, \
                1 hertz, comma, 2 hertz, comma, \
                1 joule, comma, 2 joules, comma, \
                1 katal, comma, 2 katals, comma, \
                1 lumen, comma, 2 lumens, comma, \
                1 lux, comma, 2 lux")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 quetta-becquerel, comma; 2 ronna-becquerels; comma; \
                1 yotta-coulomb, comma; 2 zetta-coulombs, comma; \
                1 exa-farad, comma; 2 peta-farads, comma; \
                1 tera-gray, comma; 2 giga-grays, comma; \
                1 mega-henry, comma; 2 kilo-henries, comma; \
                1 deka-hertz, comma; 2 deci-hertz, comma; \
                1 centi-joule, comma; 2 milli-joules, comma; \
                1 micro-katal, comma; 2 nano-katals, comma; \
                1 pico-lumen, comma; 2 femto-lumens, comma; \
                1 atto-lux, comma; 2 zepto-lux, comma; \
                1 milli-degree celsius; comma; 2 micro-degrees celsius; comma; \
                1 pico-degree celsius; comma; 2 nano-degrees celsius")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 newton, comma, 2 newtons, comma, \
                1 ohm, comma, 2 ohms, comma, \
                1 ohm, comma, 2 ohms, comma, \
                1 pascal, comma, 2 pascals, comma, \
                1 siemens, comma, 2 siemens, comma, \
                1 sievert, comma; 2 sieverts, comma, \
                1 tesla, comma, 2 teslas, comma, \
                1 volt, comma, 2 volts, comma, \
                1 watt, comma, 2 watts, comma, \
                1 weber, comma, 2 webers")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 quecto-newton, comma; 2 ronto-newtons, comma; \
                1 yocto-ohm, comma; 2 zepto-ohms, comma; \
                1 atto-ohm, comma; 2 femto-ohms, comma; \
                1 pico-pascal, comma; 2 nano-pascals, comma; \
                1 micro-siemens, comma; 2 milli-siemens, comma; \
                1 centi-sievert, comma; 2 deci-sieverts, comma; \
                1 deka-tesla, comma; 2 hecto-teslas, comma; \
                1 kilo-volt, comma; 2 mega-volts, comma; \
                1 giga-watt, comma; 2 tera-watts, comma; \
                1 peta-weber, comma; 2 exa-webers")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 litre, comma, 2 litres, comma, \
                1 litre, comma, 2 litres, comma, \
                1 litre, comma, 2 litres, comma, \
                1 metric ton, comma; 2 metric tons, comma, \
                1 dalton, comma, 2 daltons, comma, \
                1 neper, comma, 2 nepers, comma; \
                1 atomic mass unit, comma; 2 atomic mass units, comma; \
                1 electronvolt, comma; 2 electronvolts, comma, \
                1 radian, comma, 2 radians, comma, \
                1 steradian, comma; 2 steradians, comma, \
                1 annum, comma, 2 annums, comma, \
                1 arcsecond, comma; 2 arcseconds, comma, \
                1 bit, comma, 2 bits, comma, \
                1 byte, comma, 2 bytes, comma, \
                1 baud, comma, 2 bauds")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 quetta-litre, comma; 2 ronna-litres, comma; \
                1 yotta-litre, comma; 2 zetta-litres, comma; \
                1 exa-litre, comma; 2 peta-litres, comma; \
                1 tera-metric ton, comma; 2 giga-metric tons; comma; \
                1 mega-dalton, comma; 2 kilo-daltons, comma; \
                1 deci-neper, comma; 2 centi-nepers, comma; \
                1 hecto-atomic mass unit; comma; 2 deka-atomic mass units; comma; \
                1 milli-electronvolt, comma; 2 micro-electronvolts; comma; \
                1 nano-radian, comma; 2 pico-radians, comma; \
                1 femto-steradian, comma; 2 atto-steradians; comma; \
                1 giga-annum, comma; 2 mega-annums, comma; \
                1 zepto-arcsecond, comma; 2 yocto-arcseconds; comma; \
                1 kilo-bit, comma; 2 mega-bits, comma; \
                1 giga-byte, comma; 2 tera-bytes, comma; \
                1 tera-baud, comma; 2 exa-bauds")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 second, comma, 2 seconds, comma, \
                1 second, comma, 2 seconds, comma, \
                1 minute, comma, 2 minutes, comma, \
                1 minute, comma, 2 minutes, comma, \
                1 minute, comma, 2 minutes, comma, \
                1 hour, comma, 2 hours, comma, \
                1 hour, comma, 2 hours, comma, \
                1 hour, comma, 2 hours, comma, \
                1 day, comma, 2 days, comma, \
                1 day, comma, 2 days, comma, \
                1 week, comma, 2 weeks, comma, \
                1 week, comma, 2 weeks, comma, \
                1 year, comma, 2 years, comma, \
                1 year, comma, 2 years")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 degree, comma, 2 degrees, comma, \
                1 degree, comma, 2 degrees, comma, \
                1 arcminute, comma; 2 arcminutes, comma, \
                1 arcminute, comma; 2 arcminutes, comma, \
                1 arcminute, comma; 2 arcminutes, comma, \
                1 arcminute, comma; 2 arcminutes, comma, \
                1 arcsecond, comma; 2 arcseconds, comma, \
                1 arcsecond, comma; 2 arcseconds")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 astronomical unit, comma; 2 astronomical units, comma, \
                1 light year, comma; 2 light years, comma, \
                1 parsec, comma, 2 parsecs, comma, \
                1 angstrom, comma; 2 angstroms, comma, \
                1 angstrom, comma; 2 angstroms, comma, \
                1 fermi, comma, 2 fermis")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 hectare, comma; 2 hectares, comma, \
                1 decibel, comma; 2 decibels, comma, \
                1 atmosphere, comma; 2 atmospheres, comma; \
                1 atomic mass unit, comma; 2 atomic mass units, comma, \
                1 bar, comma, 2 bars, comma, \
                1 calorie, comma; 2 calories, comma, \
                1 curie, comma, 2 curies, comma, \
                1 gradian, comma; 2 gradians, comma, \
                1 molar, comma, 2 molars, comma, \
                1 roentgen, comma; 2 roentgens, comma; \
                1 revolution per minute, comma; 2 revolutions per minute, comma, \
                1 fluid dram, comma; 2 fluid drams, comma, \
                1 m-h-o, comma, 2 m-h-os, comma, \
                1 dyne, comma, 2 dynes, comma, \
                1 erg, comma, 2 ergs")?;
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
    test("en", "SimpleSpeak", expr, 
        "1 kibi-bit, comma; 2 kibi-bits, comma, \
                1 mebi-bit, comma; 2 mebi-bits, comma, \
                1 gibi-bit, comma; 2 gibi-bits, comma, \
                1 tebi-bit, comma; 2 tebi-bits, comma, \
                1 pebi-bit, comma; 2 pebi-bits, comma, \
                1 exbi-bit, comma; 2 exbi-bits, comma, \
                1 zebi-bit, comma; 2 zebi-bits, comma, \
                1 yobi-bit, comma; 2 yobi-bits, comma, \
                1 kibi-byte, comma; 2 kibi-bytes, comma, \
                1 mebi-byte, comma; 2 mebi-bytes, comma, \
                1 gibi-byte, comma; 2 gibi-bytes, comma, \
                1 tebi-byte, comma; 2 tebi-bytes, comma, \
                1 pebi-byte, comma; 2 pebi-bytes, comma, \
                1 exbi-byte, comma; 2 exbi-bytes, comma, \
                1 zebi-byte, comma; 2 zebi-bytes, comma, \
                1 yobi-byte, comma; 2 yobi-bytes")?;
                return Ok(());

}


#[test]
fn si_other_numbers() -> Result<()> {
    let expr = r#"<math><mn>1.0</mn><mi intent=":unit">l</mi><mo>,</mo>
                            <mn>2.0</mn><mo>&#xA0;</mo><mi intent=":unit">m</mi><mo>,</mo>
                            <mi>x</mi><mo>&#xA0;</mo><mi intent=":unit">ms</mi><mo>,</mo>
                            <mi>y</mi><mi intent=":unit">µs</mi><mo>,</mo>
                            <mi intent=":unit">dag</mi><mo>,</mo>
                            <mn>1235</mn><mi intent=":unit">daN</mi><mo>,</mo>
                            <mn>2.5</mn><mi intent=":unit">&#xB5;sec</mi><mo>,</mo>
                            <mn>32.34</mn><mi intent=":unit">mol</mi></math>"#;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr,
            "1.0 l comma, 2.0 m comma; x milli-seconds, comma; y micro-seconds, comma, \
                    deka-grams, comma; 1235 deka-newtons; comma; 2.5 micro-seconds; comma; 32.34 moles")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
            "1.0 litre, comma; 2.0 metres, comma; x milli-seconds, comma; y micro-seconds, comma, \
                    deka-grams, comma; 1235 deka-newtons; comma; 2.5 micro-seconds; comma; 32.34 moles")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "1.0 litre, comma; 2.0 metres, comma; x milli-seconds, comma; y micro-seconds, comma, \
                    deka-grams, comma; 1235 deka-newtons; comma; 2.5 micro-seconds; comma; 32.34 moles")?;
                    return Ok(());

}


#[test]
fn test_mtext_inference() -> Result<()> {
    let expr = r#"<math><mo>[</mo>
                <mn>1</mn><mtext>t</mtext><mo>,</mo>
                <mn>2</mn><mtext>PA</mtext><mo>,</mo>
                <mn>3</mn><mtext>Pa</mtext><mo>,</mo>
                <mn>4.5</mn><mtext>mT</mtext>
            <mo>]</mo></math>"#;
    test("en", "SimpleSpeak", expr, 
        "open bracket; 1 metric ton, comma; 2 peta-amps, comma, \
                3 pascals, comma; 4.5 milli-teslas; close bracket")?;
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
        test("en", "SimpleSpeak", expr, 
            "3 metres, comma; 1 kilo-metre, comma, 3 metres, comma; 3 tenths farads, comma; m sub min end sub")?;
            return Ok(());

    }

/// Derived unit with :unit on the outer mrow; "/" should be "per".
#[test]
fn derived_unit_watts_per_metre_squared() -> Result<()> {
    let expr = r#"<math>
        <mrow intent=":unit">
            <mi>W</mi>
            <mo>/</mo>
            <msup>
                <mi>m</mi>
                <mn>2</mn>
            </msup>
        </mrow>
    </math>"#;
    test("en", "SimpleSpeak", expr, "watts per metre squared")?;
    test("en", "ClearSpeak", expr, "watts per metre squared")?;
    Ok(())
}

/// A variable before a unit uses VariableBeforeUnitPlural (same → last): plural form.
#[test]
fn variable_before_unit_is_plural() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi>
        <mi intent=":unit">m</mi>
    </math>"#;
    test("en", "SimpleSpeak", expr, "x metres")?;
    test("en", "ClearSpeak", expr, "x metres")?;
    return Ok(());
}

/// Parentheses grouping a unit numerator or denominator are not spoken.
#[test]
fn unit_quotient_grouping_parens_are_silent() -> Result<()> {
    let expr = r#"<math>
        <mn>5</mn>
        <mi intent=":unit">J</mi>
        <mo>/</mo>
        <mo>(</mo>
        <mi intent=":unit">kg</mi>
        <mo>·</mo>
        <mi intent=":unit">K</mi>
        <mo>)</mo>
    </math>"#;
    test("en", "SimpleSpeak", expr, "5; joules per, kilo-gram kelvins")?;
    test("en", "ClearSpeak", expr, "5; joules per, kilo-gram kelvins")?;
    let numerator = r#"<math>
        <mo>(</mo>
        <mi intent=":unit">N</mi>
        <mo>·</mo>
        <mi intent=":unit">m</mi>
        <mo>)</mo>
        <mo>/</mo>
        <mi intent=":unit">s</mi>
    </math>"#;
    test("en", "SimpleSpeak", numerator, "newton metres, per second")?;
    test("en", "ClearSpeak", numerator, "newton metres, per second")?;
    return Ok(());
}

/// Unit product with ·; multiplication is silent and only the last factor is plural.
#[test]
fn derived_unit_newton_metres() -> Result<()> {
    let expr = r#"<math>
        <mrow intent=":unit">
            <mi>N</mi>
            <mo>⋅</mo>
            <mi>m</mi>
        </mrow>
    </math>"#;
    test("en", "SimpleSpeak", expr, "newton metres")?;
    test("en", "ClearSpeak", expr, "newton metres")?;
    Ok(())
}

/// Juxtaposed unit letters under :unit (invisible times inserted by canonicalize).
#[test]
fn derived_unit_watt_hours_invisible_times() -> Result<()> {
    let expr = r#"<math>
        <mrow intent=":unit">
            <mi>W</mi>
            <mi>h</mi>
        </mrow>
    </math>"#;
    test("en", "SimpleSpeak", expr, "watt hours")?;
    test("en", "ClearSpeak", expr, "watt hours")?;
    Ok(())
}

/// K·Wh: Wh is not in the English unit definitions, so it is spoken as text.
#[test]
fn derived_unit_kelvin_wh() -> Result<()> {
    let expr = r#"<math>
        <mrow intent=":unit">
            <mi>K</mi>
            <mo>·</mo>
            <mi>Wh</mi>
        </mrow>
    </math>"#;
    test("en", "SimpleSpeak", expr, "kelvin Whs")?;
    test("en", "ClearSpeak", expr, "kelvin Whs")?;
    Ok(())
}

/// Mixed product and quotient: kg⋅m/s².
#[test]
fn derived_unit_kg_m_per_s_squared() -> Result<()> {
    let expr = r#"<math>
        <mrow intent=":unit">
            <mi>kg</mi>
            <mo>⋅</mo>
            <mi>m</mi>
            <mo>/</mo>
            <msup>
                <mi>s</mi>
                <mn>2</mn>
            </msup>
        </mrow>
    </math>"#;
    // "kg" is spoken via SI prefix + unit ("kilo-gram"); a short pause separates product factors.
    test("en", "SimpleSpeak", expr, "kilo-gram, metres per second squared")?;
    test("en", "ClearSpeak", expr, "kilo-gram, metres per second squared")?;
    Ok(())
}

/// Coefficient 1 with a compound unit stays singular on every factor.
#[test]
fn derived_unit_one_newton_metre() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn>
        <mrow intent=":unit">
            <mi>N</mi>
            <mo>⋅</mo>
            <mi>m</mi>
        </mrow>
    </math>"#;
    test("en", "SimpleSpeak", expr, "1 newton metre")?;
    test("en", "ClearSpeak", expr, "1 newton metre")?;
    return Ok(());
}

/// A lone normal known unit token is not confirmed without quantity/product/equality context.
#[test]
fn lone_likely_unit_not_spoken_as_unit() -> Result<()> {
    let expr = r#"<math><mi mathvariant="normal">m</mi></math>"#;
    test("en", "SimpleSpeak", expr, "m")?;
    test("en", "ClearSpeak", expr, "m")?;
    return Ok(());
}

/// SI derived unit as base-unit product: N = kg · m · s⁻² (mathvariant=normal, no :unit).
#[test]
fn derived_unit_newton_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">N</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <mi mathvariant="normal">m</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "newtons is equal to; kilo-gram metre seconds to the negative 2")?;
    test("en", "ClearSpeak", expr, "newtons is equal to; kilo-gram metre seconds to the negative 2 power")?;
    return Ok(());
}

/// J = kg · m² · s⁻².
#[test]
fn derived_unit_joule_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">J</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mn>2</mn>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "joules is equal to; kilo-gram metre squared seconds to the negative 2")?;
    test("en", "ClearSpeak", expr, "joules is equal to; kilo-gram metre squared seconds to the negative 2 power")?;
    return Ok(());
}

/// W = kg · m² · s⁻³.
#[test]
fn derived_unit_watt_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">W</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mn>2</mn>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>3</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "watts is equal to; kilo-gram metre squared seconds to the negative 3")?;
    test("en", "ClearSpeak", expr, "watts is equal to; kilo-gram metre squared seconds to the negative 3 power")?;
    return Ok(());
}

/// Pa = kg · m⁻¹ · s⁻².
#[test]
fn derived_unit_pascal_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">Pa</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mrow><mo>-</mo><mn>1</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "pascals is equal to; kilo-gram metre to the negative 1, seconds to the negative 2")?;
    test("en", "ClearSpeak", expr, "pascals is equal to; kilo-gram metre to the negative 1 power; seconds to the negative 2 power")?;
    return Ok(());
}

/// Hz = s⁻¹.
#[test]
fn derived_unit_hertz_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">Hz</mi>
        <mo>=</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>1</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "hertz is equal to, seconds to the negative 1")?;
    test("en", "ClearSpeak", expr, "hertz is equal to, seconds to the negative 1 power")?;
    return Ok(());
}

/// C = s · A.
#[test]
fn derived_unit_coulomb_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">C</mi>
        <mo>=</mo>
        <mi mathvariant="normal">s</mi>
        <mo>&#xB7;</mo>
        <mi mathvariant="normal">A</mi>
    </math>"#;
    test("en", "SimpleSpeak", expr, "coulombs is equal to, second amps")?;
    test("en", "ClearSpeak", expr, "coulombs is equal to, second amps")?;
    return Ok(());
}

/// V = kg · m² · s⁻³ · A⁻¹.
#[test]
fn derived_unit_volt_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">V</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mn>2</mn>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>3</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">A</mi>
            <mrow><mo>-</mo><mn>1</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "volts is equal to; kilo-gram metre squared second to the negative 3, amps to the negative 1")?;
    test("en", "ClearSpeak", expr, "volts is equal to; kilo-gram metre squared second to the negative 3 power, amps to the negative 1 power")?;
    return Ok(());
}

/// Ω = kg · m² · s⁻³ · A⁻².
#[test]
fn derived_unit_ohm_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">&#x3A9;</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mn>2</mn>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>3</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">A</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "ohms is equal to; kilo-gram metre squared second to the negative 3, amps to the negative 2")?;
    test("en", "ClearSpeak", expr, "ohms is equal to; kilo-gram metre squared second to the negative 3 power, amps to the negative 2 power")?;
    return Ok(());
}

/// T = kg · s⁻² · A⁻¹.
#[test]
fn derived_unit_tesla_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">T</mi>
        <mo>=</mo>
        <mi mathvariant="normal">kg</mi>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">A</mi>
            <mrow><mo>-</mo><mn>1</mn></mrow>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "teslas is equal to; kilo-gram second to the negative 2, amps to the negative 1")?;
    test("en", "ClearSpeak", expr, "teslas is equal to; kilo-gram second to the negative 2 power, amps to the negative 1 power")?;
    return Ok(());
}

/// `$x` uses currency rules with VariableBeforeUnitPlural (plural like a non-one amount).
#[test]
fn currency_variable_amount_is_plural() -> Result<()> {
    let expr = r#"<math><mo>$</mo><mi>x</mi></math>"#;
    test("en", "SimpleSpeak", expr, "x dollars")?;
    test("en", "ClearSpeak", expr, "x dollars")?;
    return Ok(());
}

/// Currency rates: `€5/l` should pluralize like a unit numerator (`euros per litre`).
#[test]
fn currency_per_unit() -> Result<()> {
    let expr = r#"<math><mfrac><mrow><mi>€</mi><mn>5</mn></mrow><mi mathvariant="normal">l</mi></mfrac></math>"#;
    test("en", "SimpleSpeak", expr, "5 euros per litre")?;
    test("en", "ClearSpeak", expr, "5 euros per litre")?;

    let expr = r#"<math><mn>5</mn><mfrac><mi>€</mi><mi mathvariant="normal">l</mi></mfrac></math>"#;
    test("en", "SimpleSpeak", expr, "5 euros per litre")?;
    test("en", "ClearSpeak", expr, "5 euros per litre")?;

    let expr = r#"<math><mrow><mi>€</mi><mn>5</mn><mo>/</mo><mi mathvariant="normal">l</mi></mrow></math>"#;
    test("en", "SimpleSpeak", expr, "5 euros per litre")?;
    test("en", "ClearSpeak", expr, "5 euros per litre")?;

    let expr = r#"<math><mrow><mi>€</mi><mn>1</mn><mo>/</mo><mi mathvariant="normal">l</mi></mrow></math>"#;
    test("en", "SimpleSpeak", expr, "1 euro per litre")?;
    test("en", "ClearSpeak", expr, "1 euro per litre")?;

    // Postfix amount binds before the solidus: `(5 €) / l`.
    let expr = r#"<math><mrow><mn>5</mn><mi>€</mi><mo>/</mo><mi mathvariant="normal">l</mi></mrow></math>"#;
    test("en", "SimpleSpeak", expr, "5 euros, per litre")?;
    test("en", "ClearSpeak", expr, "5 euros, per litre")?;
    return Ok(());
}

/// A number and its unit or currency symbol in one 'mn' are spoken as a quantity.
#[test]
fn unit_and_currency_in_mn() -> Result<()> {
    test("en", "SimpleSpeak", "<math><mn>1 €</mn></math>", "1 euro")?;
    test("en", "SimpleSpeak", "<math><mn>$ 5</mn></math>", "5 dollars")?;
    test("en", "SimpleSpeak", "<math><mn>−$5</mn></math>", "negative 5 dollars")?;
    test("en", "SimpleSpeak", "<math><mn>1 m</mn></math>", "1 metre")?;
    test("en", "SimpleSpeak", "<math><mn>20dB</mn></math>", "20 decibels")?;
    test("en", "SimpleSpeak", "<math><mn>5 kg</mn><mo>+</mo><mn>3 kg</mn></math>", "5 kilo-grams, plus 3 kilo-grams")?;
    return Ok(());
}

/// F = kg⁻¹ · m⁻² · s⁴ · A².
#[test]
fn derived_unit_farad_base_expansion() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="normal">F</mi>
        <mo>=</mo>
        <msup>
            <mi mathvariant="normal">kg</mi>
            <mrow><mo>-</mo><mn>1</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">m</mi>
            <mrow><mo>-</mo><mn>2</mn></mrow>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">s</mi>
            <mn>4</mn>
        </msup>
        <mo>&#xB7;</mo>
        <msup>
            <mi mathvariant="normal">A</mi>
            <mn>2</mn>
        </msup>
    </math>"#;
    test("en", "SimpleSpeak", expr, "farads is equal to; kilo-gram to the negative 1, metre to the negative 2, second to the fourth, amps squared")?;
    test("en", "ClearSpeak", expr, "farads is equal to; kilo-gram to the negative 1 power, metre to the negative 2 power, second to the fourth power, amps squared")?;
    return Ok(());
}

#[test]
fn unit_after_power_of_ten() -> Result<()> {
    // scientific notation: the unit comes right after the power of ten (#391)
    test("en", "ClearSpeak", r#"<math><mn>3</mn><mo>×</mo><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">g</mi></math>"#, "3 times 10 to the sixth power, grams")?;
    test("en", "ClearSpeak", r#"<math><mn>2</mn><mo>×</mo><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup><mi mathvariant="normal">m</mi></math>"#, "2 times 10 to the negative 3 power, metres")?;
    test("en", "ClearSpeak", r#"<math><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">kg</mi></math>"#, "10 to the sixth power, kilo-grams")?;
    test("en", "SimpleSpeak", r#"<math><mn>3</mn><mo>×</mo><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant="normal">g</mi></math>"#, "3 times 10 to the sixth grams")?;
    return Ok(());
}

#[test]
fn unit_after_parens_is_not_times() -> Result<()> {
    // a unit after a parenthesized amount is not multiplied: "(1.2 ± 0.1) m" does not say "times metres"
    let expr = r#"<math>
        <mrow><mo>(</mo><mn>1.2</mn><mo>±</mo><mn>0.1</mn><mo>)</mo></mrow>
        <mi intent=":unit">m</mi>
    </math>"#;
    test("en", "SimpleSpeak", expr, "open paren, 1.2 plus or minus 0.1, close paren; metres")?;
    test("en", "ClearSpeak", expr, "open paren, 1.2 plus or minus 0.1, close paren; metres")?;
    return Ok(());
}

#[test]
fn abbreviated_units_with_periods() -> Result<()> {
    // An abbreviation keeps its periods (canonicalize puts them in its mi), and a unit is still spoken
    // by looking it up without them: "yd." is "yards", "m.p.h." is "miles per hour".
    test("en", "SimpleSpeak", r#"<math><mn>2</mn><msup><mtext>&#xA0;yd.</mtext><mn>2</mn></msup></math>"#, "2 yards squared")?;
    test("en", "SimpleSpeak", r#"<math><mn>10</mn><mtext>&#xA0;</mtext><mi>m</mi><mo>.</mo><mi>p</mi><mo>.</mo><mi>h</mi><mo>.</mo></math>"#, "10 miles per hour")?;
    test("en", "ClearSpeak", r#"<math><mn>2</mn><mtext>&#xA0;</mtext><mrow><mi>mi</mi><mo>.</mo></mrow><mo>/</mo><mrow><mi>min</mi><mo>.</mo></mrow></math>"#, "2 miles per minute")?;
    return Ok(());
}

/// kWh is in the unit list by itself (there is no "Wh"), so it is a unit after a number even if it isn't marked as one.
#[test]
fn kilowatt_hours() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mi>kWh</mi><mo>,</mo>
        <mn>2</mn><mi>kWh</mi><mo>,</mo>
        <mn>5</mn><mi intent=":unit">kWh</mi>
    </math>"#;
    test("en", "SimpleSpeak", expr, "1 kilowatt hour, comma; 2 kilowatt hours, comma; 5 kilowatt hours")?;
    return Ok(());
}
