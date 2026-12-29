/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

// AI generated
#[test]
fn salt() -> Result<()> {
  let expr = "<math><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy n a; láthatatlan elválasztó, nagy c l")?;
  return Ok(());

}

// AI generated
#[test]
fn water() -> Result<()> {
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "nagy h, 2, láthatatlan elválasztó, nagy o")?;
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "nagy h, alsó index 2, láthatatlan elválasztó, nagy o")?;
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "nagy h, alsó index 2, láthatatlan elválasztó, nagy o")?;
  return Ok(());

}

// AI generated
#[test]
fn carbon() -> Result<()> {
  let expr = "<math><mi>C</mi></math>";     // not enough to trigger recognition
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy c")?;
  return Ok(());

}

// AI generated
#[test]
fn sulfate() -> Result<()> {
  let expr = "<math><mrow><msup>
          <mrow><mo>[</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
          <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
      </msup></mrow></math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "nyitott zárójel; nagy s; láthatatlan elválasztó, nagy o, alsó index 4; zárójel felső index 2 mínusz")?;
  return Ok(());

}

// AI generated
#[test]
fn aluminum_sulfate() -> Result<()> {
  let expr = "<math><mrow><msub><mi>Al</mi><mn>2</mn></msub>
          <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub></mrow></math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "nagy a l, 2, láthatatlan elválasztó; nyitott zárójel; nagy s; láthatatlan elválasztó, nagy o, 4; zárt zárójel 3")?;
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "nagy a l, alsó index 2, láthatatlan elválasztó; nyitott zárójel; nagy s; láthatatlan elválasztó, nagy o, alsó index 4; zárt zárójel alsó index 3")?;
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "nagy a l, alsó index 2, láthatatlan elválasztó; nyitott zárójel; nagy s; láthatatlan elválasztó, nagy o, alsó index 4; zárt zárójel alsó index 3")?;
  return Ok(());

}

// AI generated
#[test]
fn ethanol_bonds() -> Result<()> {
  let expr = "<math>
          <mrow>
              <mi>C</mi>
              <msub>  <mi>H</mi> <mn>3</mn> </msub>
              <mo>&#x2212;</mo>
              <mi>C</mi>
              <msub>  <mi>H</mi> <mn>2</mn> </msub>
              <mo>&#x2212;</mo>
              <mi>O</mi>
              <mi>H</mi>
          </mrow>
      </math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "nagy c; láthatatlan elválasztó, nagy h, 3 egyes kötés nagy c; láthatatlan elválasztó, nagy h, 2 egyes kötés nagy o; láthatatlan elválasztó, nagy h")?;

  return Ok(());

}

// AI generated
#[test]
fn dichlorine_hexoxide() -> Result<()> {
  let expr = "<math><mrow>
      <msup>
        <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>2</mn></msub><mo>]</mo></mrow>
        <mo>+</mo>
      </msup>
      <msup>
        <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
        <mo>-</mo>
      </msup>
    </mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], 
    expr, "nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, 2; zárójel plusz; láthatatlan elválasztó; nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, 4; zárójel mínusz")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], 
    expr, "nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, alsó index 2; zárójel felső index plusz; láthatatlan elválasztó; nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, alsó index 4; zárójel felső index mínusz")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], 
    expr, "nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, alsó index 2; zárójel felső index plusz; láthatatlan elválasztó; nyitott zárójel; nagy c l; láthatatlan elválasztó, nagy o, alsó index 4; zárójel felső index mínusz")?;
                          return Ok(());

}


// AI generated
#[test]
fn ethylene_with_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>=</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy h, 2, láthatatlan elválasztó, nagy c, kettős kötés nagy c; láthatatlan elválasztó, nagy h, 2")?;
  return Ok(());

}

// AI generated
#[test]
fn ferric_chloride_aq() -> Result<()> {
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>aq</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy f e; láthatatlan elválasztó, nagy c l, 3, láthatatlan elválasztó, vizes oldat")?;
  return Ok(());

  }

// AI generated
#[test]
fn ethylene_with_colon_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>::</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy h, 2, láthatatlan elválasztó, nagy c, kettős kötés nagy c; láthatatlan elválasztó, nagy h, 2")?;
  return Ok(());

}

// AI generated
#[test]
fn beta_decay() -> Result<()> {
  let expr = "<math>
      <mmultiscripts>
        <mtext>C</mtext>
        <mprescripts />
        <mn>6</mn>
        <mn>14</mn>
      </mmultiscripts>
      <mo>&#x2192;</mo>
      <mmultiscripts>
        <mtext>N</mtext>
        <mprescripts />
        <mn>7</mn>
        <mn>14</mn>
      </mmultiscripts>
      <mo>+</mo>
      <mmultiscripts>
        <mtext>e</mtext>
        <mprescripts />
        <mrow>
          <mo>&#x2212;</mo>
          <mn>1</mn>
        </mrow>
        <mn>0</mn>
      </mmultiscripts>
    </math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, nagy c; keletkezik, 14, 7, nagy n; plusz 0, negatív 1, e")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 7, nagy n; plusz, felső index 0, alsó index negatív 1, e")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 7, nagy n; plusz, felső index 0, alsó index negatív 1, e")?;
      return Ok(());

}

// AI generated
#[test]
fn mhchem_beta_decay() -> Result<()> {
  let expr = "<math>
      <mrow>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mn>6</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mn>14</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mspace width='-0.083em'></mspace>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mn>2</mn>
                </mphantom>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mrow>
                  <mpadded height='0'>
                    <mn>6</mn>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0'>
                <mrow>
                  <mpadded width='0'>
                    <mphantom>
                      <mn>2</mn>
                    </mphantom>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mn>14</mn>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mrow>
          <mi mathvariant='normal'>C</mi>
        </mrow>
        <mrow></mrow>
        <mrow>
          <mo stretchy='false'>&#x27F6;</mo>
        </mrow>
        <mrow></mrow>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mn>7</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mn>14</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mspace width='-0.083em'></mspace>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mn>2</mn>
                </mphantom>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mrow>
                  <mpadded height='0'>
                    <mn>7</mn>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0'>
                <mrow>
                  <mpadded width='0'>
                    <mphantom>
                      <mn>2</mn>
                    </mphantom>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mn>14</mn>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mrow>
          <mi mathvariant='normal'>N</mi>
        </mrow>
        <mrow></mrow>
        <mo>+</mo>
        <mrow></mrow>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mo>&#x2212;</mo>
                  <mn>1</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0' depth='0'>
                <mphantom>
                  <mn>0</mn>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mspace width='-0.083em'></mspace>
        <msubsup>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mi>A</mi>
                </mphantom>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mn>2</mn>
                </mphantom>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mrow>
                  <mpadded height='0'>
                    <mo>&#x2212;</mo>
                    <mn>1</mn>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
          </mrow>
          <mrow>
            <mrow>
              <mpadded height='0'>
                <mrow>
                  <mpadded width='0'>
                    <mphantom>
                      <mn>2</mn>
                    </mphantom>
                  </mpadded>
                </mrow>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded width='0' lspace='-1width'>
                <mn>0</mn>
              </mpadded>
            </mrow>
          </mrow>
        </msubsup>
        <mrow>
          <mi mathvariant='normal'>e</mi>
        </mrow>
      </mrow>
    </math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, nagy c; keletkezik, 14, 7, nagy n; plusz 0, negatív 1, e")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 7, nagy n; plusz, felső index 0, alsó index negatív 1, e")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 7, nagy n; plusz, felső index 0, alsó index negatív 1, e")?;
      return Ok(());

}

// AI generated
#[test]
fn hcl_na_yields() -> Result<()> {
    let expr = "<math> <mrow>
      <mn>2</mn><mi>H</mi><mi>Cl</mi><mo>+</mo><mn>2</mn><mtext>Na</mtext>
      <mo>&#x2192;</mo>
      <mn>2</mn><mtext>Na</mtext><mi>Cl</mi><mo>+</mo>
      <msub> <mi>H</mi> <mn>2</mn> </msub>
      </mrow>
    </math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
        "2, nagy h; láthatatlan elválasztó, nagy c l; plusz 2 nagy n a; reakcióba lép, és keletkezik; 2, nagy n a; láthatatlan elválasztó, nagy c l; plusz nagy h, alsó index 2")?;
        return Ok(());

}

// AI generated
#[test]
fn mhchem_so4_2plus() -> Result<()> {
  let expr = "<math>
    <mrow>
      <mrow>
        <mi>SO</mi>
      </mrow>
      <msub>
        <mrow>
          <mrow>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
          </mrow>
        </mrow>
        <mrow>
          <mrow>
            <mpadded height='0'>
              <mn>4</mn>
            </mpadded>
          </mrow>
        </mrow>
      </msub>
      <msup>
        <mrow>
          <mrow>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
          </mrow>
        </mrow>
        <mrow>
          <mn>2</mn>
          <mo>+</mo>
        </mrow>
      </msup>
    </mrow>
  </math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy s; láthatatlan elválasztó, nagy o, 4, 2 plusz")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy s; láthatatlan elválasztó; nagy o, alsó index 4, felső index 2 plusz")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "nagy s; láthatatlan elválasztó; nagy o, alsó index 4, felső index 2 plusz")?;
  return Ok(());

}


// AI generated
#[test]
fn mhchem_hcl_aq_etc() -> Result<()> {
  let expr = "<math>
    <mrow>
      <mn>2</mn>
      <mstyle scriptlevel='0'>
        <mspace width='0.167em'></mspace>
      </mstyle>
      <mrow>
        <mi>HCl</mi>
      </mrow>
      <mspace width='0.111em'></mspace>
      <mo stretchy='false'>(</mo>
      <mrow>
        <mi>aq</mi>
      </mrow>
      <mo stretchy='false'>)</mo>
      <mrow></mrow>
      <mo>+</mo>
      <mrow></mrow>
      <mn>2</mn>
      <mstyle scriptlevel='0'>
        <mspace width='0.167em'></mspace>
      </mstyle>
      <mrow>
        <mi>Na</mi>
      </mrow>
      <mspace width='0.111em'></mspace>
      <mo stretchy='false'>(</mo>
      <mrow>
        <mi mathvariant='normal'>s</mi>
      </mrow>
      <mo stretchy='false'>)</mo>
      <mrow></mrow>
      <mrow>
        <mo stretchy='false'>&#x27F6;</mo>
      </mrow>
      <mrow></mrow>
      <mn>2</mn>
      <mstyle scriptlevel='0'>
        <mspace width='0.167em'></mspace>
      </mstyle>
      <mrow>
        <mi>NaCl</mi>
      </mrow>
      <mspace width='0.111em'></mspace>
      <mo stretchy='false'>(</mo>
      <mrow>
        <mi>aq</mi>
      </mrow>
      <mo stretchy='false'>)</mo>
      <mrow></mrow>
      <mo>+</mo>
      <mrow></mrow>
      <mrow>
        <mi mathvariant='normal'>H</mi>
      </mrow>
      <msub>
        <mrow>
          <mrow>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
          </mrow>
        </mrow>
        <mrow>
          <mrow>
            <mpadded height='0'>
              <mn>2</mn>
            </mpadded>
          </mrow>
        </mrow>
      </msub>
      <mspace width='0.111em'></mspace>
      <mo stretchy='false'>(</mo>
      <mrow>
        <mi mathvariant='normal'>g</mi>
      </mrow>
      <mo stretchy='false'>)</mo>
    </mrow>
  </math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2; nagy h; láthatatlan elválasztó, nagy c l; láthatatlan elválasztó, vizes oldat; plusz; 2, nagy n a; láthatatlan elválasztó, szilárd; keletkezik; 2; nagy n a; láthatatlan elválasztó, nagy c l; láthatatlan elválasztó, vizes oldat; plusz, nagy h, 2; láthatatlan elválasztó, gáz")?;

      return Ok(());

}


// AI generated
#[test]
fn mhchem_barbed_equilibrium() -> Result<()> {
  let expr = "<math>
    <mrow data-mjx-texclass='ORD' data-chem-equation='14'>
      <mrow data-changed='added' data-chem-equation='3'>
        <mmultiscripts data-chem-formula='1'>
          <mi data-mjx-texclass='ORD' mathvariant='normal' data-chem-element='1'>H</mi>
          <mn data-mjx-texclass='ORD'>2</mn>
          <none></none>
        </mmultiscripts>
        <mo data-changed='added' data-function-guess='true'>&#x2063;</mo>
        <mrow data-changed='added' data-chem-equation='1'>
          <mo stretchy='false'>(</mo>
          <mi data-mjx-texclass='ORD' mathvariant='normal'>g</mi>
          <mo stretchy='false'>)</mo>
        </mrow>
      </mrow>
      <mo data-chem-equation-op='1'>+</mo>
      <mrow data-changed='added' data-chem-equation='10'>
        <mrow data-changed='added' data-chem-equation='3'>
          <mmultiscripts data-chem-formula='1'>
            <mi data-mjx-texclass='ORD' mathvariant='normal' data-chem-element='1'>I</mi>
            <mn data-mjx-texclass='ORD'>2</mn>
            <none></none>
          </mmultiscripts>
          <mo data-changed='added' data-function-guess='true'>&#x2063;</mo>
          <mrow data-changed='added' data-chem-equation='1'>
            <mo stretchy='false'>(</mo>
            <mi data-mjx-texclass='ORD' mathvariant='normal'>g</mi>
            <mo stretchy='false'>)</mo>
          </mrow>
        </mrow>
        <mo data-changed='added'>&#x2062;</mo>
        <mover data-mjx-texclass='REL'>
          <mrow data-mjx-texclass='ORD' depth='0' height='0' data-changed='added'>
            <mo data-mjx-texclass='ORD' stretchy='false'>↽</mo>
            <mo data-mjx-texclass='ORD'>-</mo>
          </mrow>
          <mrow data-mjx-texclass='ORD' displaystyle='false' scriptlevel='0' data-changed='added'>
            <mo data-mjx-texclass='ORD'>-</mo>
            <mo data-mjx-texclass='ORD' stretchy='false'>⇀</mo>
          </mrow>
        </mover>
        <mo data-changed='added'>&#x2062;</mo>
        <mn>2</mn>
        <mo data-changed='added'>&#x2062;</mo>
        <mrow data-changed='added' data-chem-equation='5'>
          <mi mathvariant='normal' data-chem-element='1'>H</mi>
          <mo data-changed='added'>&#x2063;</mo>
          <mi mathvariant='normal' data-chem-element='1'>I</mi>
          <mo data-changed='added' data-function-guess='true'>&#x2063;</mo>
          <mrow data-changed='added' data-chem-equation='1'>
            <mo stretchy='false'>(</mo>
            <mi data-mjx-texclass='ORD' mathvariant='normal'>g</mi>
            <mo stretchy='false'>)</mo>
          </mrow>
        </mrow>
      </mrow>
    </mrow>
  </math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "nagy h, 2; láthatatlan elválasztó, gáz; plusz; nagy i, 2; láthatatlan elválasztó, gáz; egyensúlyban van a következővel:; 2; nagy h; láthatatlan elválasztó, nagy i; láthatatlan elválasztó, gáz")?;
      return Ok(());

}



// AI generated
#[test]
fn mhchem_roman_in_superscript() -> Result<()> {
      let expr = "<math>
      <mrow>
        <mmultiscripts>
          <mi>Fe</mi>
          <none></none>
          <mi>II</mi>
        </mmultiscripts>
        <mo>&#x2063;</mo>
        <mmultiscripts>
          <mi>Fe</mi>
          <none></none>
          <mi>III</mi>
        </mmultiscripts>
        <mo>&#x2063;</mo>
        <mmultiscripts>
          <mi mathvariant='normal' >O</mi>
          <mn>4</mn>
          <none></none>
        </mmultiscripts>
      </mrow>
    </math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "nagy f e, 2; láthatatlan elválasztó, nagy f e, 3; láthatatlan elválasztó, nagy o, 4")?;
      return Ok(());

}


// AI generated
#[test]
fn dropped_msubsup_bug_358() -> Result<()> {
      let expr = r#"<math>
          <mrow class="MJX-TeXAtom-ORD">
              <mrow class="MJX-TeXAtom-ORD">
                <mn>2</mn>
                <mspace width="thinmathspace"></mspace>
                <msubsup>
                  <mtext>SO</mtext>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mn>2</mn>
                  </mrow>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mspace width="0pt" height="0pt" depth=".2em"></mspace>
                  </mrow>
                </msubsup>
                <mo>+</mo>
                <msubsup>
                  <mtext>O</mtext>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mn>2</mn>
                  </mrow>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mspace width="0pt" height="0pt" depth=".2em"></mspace>
                  </mrow>
                </msubsup>
                <mrow class="MJX-TeXAtom-REL">
                  <mover>
                    <mrow class="MJX-TeXAtom-OP MJX-fixedlimits">
                      <mrow class="MJX-TeXAtom-ORD">
                        <mpadded height="0" depth="0">
                          <mrow class="MJX-TeXAtom-ORD">
                            <mo stretchy="false">↽<!-- ↽ --></mo>
                          </mrow>
                          <mspace width="negativethinmathspace"></mspace>
                          <mspace width="negativethinmathspace"></mspace>
                          <mrow class="MJX-TeXAtom-ORD">
                            <mo>−<!-- − --></mo>
                          </mrow>
                        </mpadded>
                      </mrow>
                    </mrow>
                    <mrow class="MJX-TeXAtom-ORD">
                        <mrow class="MJX-TeXAtom-ORD">
                          <mrow class="MJX-TeXAtom-ORD">
                            <mo>−<!-- − --></mo>
                          </mrow>
                          <mspace width="negativethinmathspace"></mspace>
                          <mspace width="negativethinmathspace"></mspace>
                          <mrow class="MJX-TeXAtom-ORD">
                            <mo stretchy="false">⇀<!-- ⇀ --></mo>
                          </mrow>
                        </mrow>
                    </mrow>
                  </mover>
                </mrow>
                <mn>2</mn>
                <mspace width="thinmathspace"></mspace>
                <msubsup>
                  <mtext>SO</mtext>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mn>3</mn>
                  </mrow>
                  <mrow class="MJX-TeXAtom-ORD">
                    <mspace width="0pt" height="0pt" depth=".2em"></mspace>
                  </mrow>
                </msubsup>
              </mrow>
          </mrow>
      </math>"#;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2, nagy s; láthatatlan elválasztó, nagy o, 2; plusz nagy o, 2; egyensúlyban van a következővel:; 2, nagy s; láthatatlan elválasztó, nagy o, 3")?;
      return Ok(());

}

#[test]
fn ferric_chloride_ac() -> Result<()> {
  // "(ac)" a spanyol/portugál "vizes oldat" rövidítés (#971)
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>ac</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy f e; láthatatlan elválasztó, nagy c l, 3, láthatatlan elválasztó, vizes oldat")?;
  return Ok(());
}

#[test]
fn hydrochloric_acid_split_ac() -> Result<()> {
  let expr = "<math><mi>H</mi><mi>Cl</mi><mo>(</mo><mi>a</mi><mi>c</mi><mo>)</mo></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "nagy h; láthatatlan elválasztó, nagy c l; láthatatlan elválasztó, vizes oldat")?;
  return Ok(());
}

#[test]
fn beta_decay_atomic_number_sum() -> Result<()> {
  let expr = "<math>
      <mmultiscripts><mi>C</mi><mprescripts/><mn>6</mn><mn>14</mn></mmultiscripts>
      <mo>&#x2192;</mo>
      <mmultiscripts><mi>N</mi><mprescripts/><mrow><mn>6</mn><mo>+</mo><mn>1</mn></mrow><mn>14</mn></mmultiscripts>
      <mo>+</mo>
      <mmultiscripts><mi>e</mi><mprescripts/><mrow><mo>&#x2212;</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts>
    </math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
    "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 6 plusz 1, nagy n; plusz, felső index 0, alsó index negatív 1, e")?;
  return Ok(());
}

#[test]
fn sulfate_empty_prescripts() -> Result<()> {
  let expr = "<math><mn>2</mn><mi>S</mi><mmultiscripts><mi>O</mi><mn>4</mn><mrow><mn>2</mn><mo>&#x2212;</mo></mrow><mprescripts/></mmultiscripts></math>";
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "2; nagy s; láthatatlan elválasztó; nagy o, alsó index 4, felső index 2 mínusz")?;
  return Ok(());
}

#[test]
fn chemistry_intent_on_child_of_math() -> Result<()> {
  // A kémiai intent lehet a math egyetlen gyerekén (az egész kifejezésen) is a math helyett;
  // mindkét esetben kémia az eredmény ("nagy c, 2 nagy q"), nem a matematikai "nagy c 2, nagy q"
  let formula_on_math = r#"<math intent=":chemical-formula"><mrow><msub><mi>C</mi><mn>2</mn></msub><mi>Q</mi></mrow></math>"#;
  let formula_on_child = r#"<math><mrow intent=":chemical-formula"><msub><mi>C</mi><mn>2</mn></msub><mi>Q</mi></mrow></math>"#;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], formula_on_math, "nagy c, 2, láthatatlan elválasztó, nagy q")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], formula_on_child, "nagy c, 2, láthatatlan elválasztó, nagy q")?;
  // Ugyanez egyenletre: a nyila "keletkezik", nem "jobbra nyíl"
  let equation_on_math = r#"<math intent=":chemical-equation"><mrow><mi>A</mi><mo>+</mo><mi>B</mi><mo>→</mo><mi>Q</mi></mrow></math>"#;
  let equation_on_child = r#"<math><mrow intent=":chemical-equation"><mi>A</mi><mo>+</mo><mi>B</mi><mo>→</mo><mi>Q</mi></mrow></math>"#;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], equation_on_math, "nagy a plusz nagy b; keletkezik nagy q")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], equation_on_child, "nagy a plusz nagy b; keletkezik nagy q")?;
  return Ok(());
}

#[test]
fn oxidation_state_then_subscript() -> Result<()> {
  // Az oxidációs szám, majd az alsó index két indexpár (ahogy a MathJax az mhchem Fe^{III}_2 kifejezéséhez készíti);
  // a római szám továbbra is szám, nem az I I I betűk
  let expr = r#"<math><mrow>
      <mmultiscripts><mi mathvariant="normal">Fe</mi><none/><mi>III</mi><mn>2</mn><none/></mmultiscripts>
      <mmultiscripts><mi mathvariant="normal">O</mi><mn>3</mn><none/></mmultiscripts>
    </mrow></math>"#;
  test("hu", "SimpleSpeak", expr, "nagy f e, felső index 3; alsó index 2; láthatatlan elválasztó, nagy o, alsó index 3")?;
  return Ok(());
}

/// N₂ + 3H₂, a nyíl, 2NH₃
fn ammonia_with(arrow: &str) -> String {
    return format!(r#"<math><mrow><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><mn>3</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub>{arrow}<mn>2</mn><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></mrow></math>"#);
}

/// A MathJax 3 MathML-je az mhchem nyilaihoz, amelyeknek nincs saját karakterük: a hosszú szigony a szigony és a "-" mrow-ja.
/// A `<<=>` rövid felső szigonya előtt `\vphantom{-}` áll, amit a kanonizálás eltávolít.
const EQUILIBRIUM: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_RIGHT: &str = r#"<mover><mo>↽</mo><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_LEFT: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow><mrow><mpadded width="0"><mphantom><mo>-</mo></mphantom></mpadded><mo>⇀</mo></mrow></mover>"#;

#[test]
fn mhchem_mathjax3_equilibrium_arrows() -> Result<()> {
  // <=> a U+1F8D1 (mindkét szigony hosszú), <=>> a U+1F8D2 (a felső, jobbra mutató hosszú), <<=> a U+1F8D3 (az alsó hosszú)
  test("hu", "SimpleSpeak", &ammonia_with(EQUILIBRIUM), "nagy n, alsó index 2, plusz, 3 nagy h, alsó index 2; egyensúlyban van a következővel:; 2, nagy n; láthatatlan elválasztó, nagy h, alsó index 3")?;
  test("hu", "SimpleSpeak", &ammonia_with(BIASED_RIGHT), "nagy n, alsó index 2, plusz, 3 nagy h, alsó index 2; jobbra eltolt egyensúlyban van a következővel:; 2, nagy n; láthatatlan elválasztó, nagy h, alsó index 3")?;
  test("hu", "SimpleSpeak", &ammonia_with(BIASED_LEFT), "nagy n, alsó index 2, plusz, 3 nagy h, alsó index 2; balra eltolt egyensúlyban van a következővel:; 2, nagy n; láthatatlan elválasztó, nagy h, alsó index 3")?;
  return Ok(());
}

#[test]
fn equilibrium_arrows_without_words() -> Result<()> {
  let reaction = |arrow: &str| format!("<math><mrow><mn>2</mn><mi>H</mi><mi>Cl</mi><mo>+</mo><mn>2</mn><mtext>Na</mtext>\
      <mo>{arrow}</mo><mn>2</mn><mtext>Na</mtext><mi>Cl</mi><mo>+</mo><msub><mi>H</mi><mn>2</mn></msub></mrow></math>");
  for (arrow, words) in [
    ("⇋", "egyensúlyban van a következővel:"),
    ("⇄", "egyensúlyban van a következővel:"),
    ("⇆", "egyensúlyban van a következővel:"),
    ("⥂", "jobbra eltolt egyensúlyban van a következővel:"),
    ("⥄", "balra eltolt egyensúlyban van a következővel:"),
    ("⥃", "balra eltolt egyensúlyban van a következővel:"),
    ("↿", "fel szigony balra"),
  ] {
    let expected = format!("2, nagy h; láthatatlan elválasztó, nagy c l; plusz 2 nagy n a; {words}; 2, nagy n a; láthatatlan elválasztó, nagy c l; plusz nagy h, alsó index 2");
    test("hu", "ClearSpeak", &reaction(arrow), &expected)?;
  }
  return Ok(());
}

#[test]
fn state_in_subscript() -> Result<()> {
  // A state in a subscript is recognized as a state, as it is on the baseline ("cap f e, solid").
  // The subscript can also have the number of atoms in it.
  let expr = "<math><msub><mi>Fe</mi><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy f e, alsó index szilárd")?;
  let expr = "<math><mi>Ca</mi><mi>C</mi><msub><mi>O</mi><mrow><mn>3</mn><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy c a; láthatatlan elválasztó, nagy c; láthatatlan elválasztó; nagy o, alsó index 3 szilárd")?;
  return Ok(());
}

#[test]
fn charge_in_overscript() -> Result<()> {
  // A charge can be written over an element. It is recognized as chemistry, so the arrow is read as a reaction.
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mo>→</mo><mover><mi>Na</mi><mo>+</mo></mover><mo>+</mo><mover><mi>Cl</mi><mo>-</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy n a; láthatatlan elválasztó, nagy c l; reakcióba lép, és keletkezik; nagy n a; plusz felett, plusz nagy c l; mínusz felett")?;
  // the same with "−" (U+2212), which is canonicalized to an overbar
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mo>→</mo><mover><mi>Na</mi><mo>+</mo></mover><mo>+</mo><mover><mi>Cl</mi><mo>−</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy n a; láthatatlan elválasztó, nagy c l; reakcióba lép, és keletkezik; nagy n a; plusz felett, plusz nagy c l; mínusz felett")?;
  // If it is known to be chemistry, a bar is a charge. Otherwise, it is a bar.
  let expr = "<math intent=':chemical-formula'><mover><mi>F</mi><mo>¯</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy f; mínusz felett")?;
  let expr = "<math intent=':chemical-formula'><mover><mrow><mi>O</mi><mi>H</mi></mrow><mo>−</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "mennyiség nagy o; láthatatlan elválasztó, nagy h; mínusz felett")?;
  let expr = "<math><mover><mi>F</mi><mo>¯</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy f felülvonás")?;
  // "x" isn't an element
  let expr = "<math><mover><mi>x</mi><mo>+</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "x, plusz felett")?;
  // means, not chemistry, even though "P" and "V" are elements
  let expr = "<math><mover><mi>P</mi><mo>¯</mo></mover><mover><mi>V</mi><mo>¯</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy p felülvonás; nagy v felülvonás")?;
  // a line segment, not carbon monoxide
  let expr = "<math><mover><mrow><mi>C</mi><mi>O</mi></mrow><mo>¯</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "vonalszakasz nagy c nagy o")?;
  return Ok(());
}

#[test]
fn elements_in_unmarked_notation() -> Result<()> {
  // All the elements in a chemical formula are marked as elements, even if they are in notation that isn't recognized as chemistry.
  // Otherwise, "Cl" is spoken as a word.
  let expr = "<math intent=':chemical-formula'><mi>K</mi><mover><mi>Cl</mi><mo>··</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy k, nagy c l; ·· felett")?;
  // the notation can be all of the formula, and the letters can be separate
  let expr = "<math intent=':chemical-formula'><munder><mrow><mi>N</mi><mi>a</mi></mrow><mi>x</mi></munder></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy n a; x alatt")?;
  return Ok(());
}

#[test]
fn elements_in_scripts() -> Result<()> {
  // Only the base can have elements in it: the "Pt" in the subscript is spoken as a word, not as an element
  let expr = "<math intent=':chemical-formula'><mi>K</mi><msub><mi>Fe</mi><mi>Pt</mi></msub></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy k; láthatatlan elválasztó, nagy f e, alsó index Pt")?;
  return Ok(());
}

#[test]
fn formulas_on_arrows() -> Result<()> {
  // What is over or under an arrow can be a formula, so its elements are marked.
  // A catalyst's elements don't need to be on the right side
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mover><mo>→</mo><mi>Pt</mi></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy n a; láthatatlan elválasztó, nagy c l; reakcióba lép, és keletkezik, nagy p t, felett; nagy n a; láthatatlan elválasztó, nagy c l")?;
  // a reactant that is only over the arrow
  let expr = "<math><mi>Na</mi><mover><mo>→</mo><msub><mi>Cl</mi><mn>2</mn></msub></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy n a; reakcióba lép, és keletkezik, nagy c l, alsó index 2 felett; nagy n a; láthatatlan elválasztó, nagy c l")?;
  // a word isn't an element
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mover><mo>→</mo><mi>heat</mi></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy n a; láthatatlan elválasztó, nagy c l; reakcióba lép, és keletkezik, heat felett; nagy n a; láthatatlan elválasztó, nagy c l")?;
  return Ok(());
}

#[test]
fn labeled_equilibrium_arrow() -> Result<()> {
  // The equilibrium phrase already ends with "with", and the label is spoken as "with ... above".
  // A label must not make that "with with". The same is true under the arrow, and for an arrow biased to one side.
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <mover><mo>⇌</mo><mi>Pt</mi></mover><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("hu", "SimpleSpeak", expr, "nagy h, alsó index 2, plusz nagy i, alsó index 2; egyensúlyban van, nagy p t, felett; 2, nagy h; láthatatlan elválasztó, nagy i")?;
  let expr = "<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <munder><mo>⇌</mo><mi>Pt</mi></munder><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("hu", "SimpleSpeak", expr, "nagy h, alsó index 2, plusz nagy i, alsó index 2; egyensúlyban van, nagy p t, alatt; 2, nagy h; láthatatlan elválasztó, nagy i")?;
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <mover><mo>⥂</mo><mi>Pt</mi></mover><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("hu", "SimpleSpeak", expr,
    "nagy h, alsó index 2, plusz nagy i, alsó index 2; jobbra eltolt egyensúlyban van, nagy p t, felett; 2, nagy h; láthatatlan elválasztó, nagy i")?;
  return Ok(());
}

#[test]
fn msubsup_in_formula() -> Result<()> {
  // A superscript in a formula is a charge or an oxidation number, not a power ("raised to the 2 minus power")
  let expr = "<math intent=':chemical-formula'><mi>S</mi><msubsup><mi>O</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy s; láthatatlan elválasztó; nagy o, alsó index 4, felső index 2 mínusz")?;
  test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "nagy s; láthatatlan elválasztó; nagy o, alsó index 4, felső index 2 mínusz")?;
  // the script words are also used in a language that has its own rules for formulas
  let expr = "<math intent=':chemical-formula'><msubsup><mi>Fe</mi><mi>P</mi><mi>V</mi></msubsup></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "nagy f e, alsó index nagy p, felső index nagy v")?;
  return Ok(());
}

#[test]
fn bonds_with_labeled_arrow() -> Result<()> {
  // "-" and "=" are bonds in an equation even if its arrow has something over it, and "=" is a double bond after "CH" as it is after "CH₂".
  let expr = "<math><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>-</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub>
    <mover><mo>→</mo><mi>Pt</mi></mover><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>-</mo><mi>C</mi><mi>H</mi><mo>=</mo>
    <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy c; láthatatlan elválasztó, nagy h, alsó index 3, egyes kötés nagy c; láthatatlan elválasztó, nagy h, alsó index 3; reakcióba lép, és keletkezik, nagy p t, felett; nagy c; láthatatlan elválasztó, nagy h, alsó index 3, egyes kötés nagy c; láthatatlan elválasztó, nagy h, kettős kötés nagy c; láthatatlan elválasztó, nagy h, alsó index 2")?;
  return Ok(());
}

#[test]
fn unmarked_operators_in_equation() -> Result<()> {
  // The intent says that this is a chemical equation, so "→" is a reaction arrow even though the letters in the scripts aren't numbers.
  let expr = "<math intent=':chemical-equation'><mmultiscripts><mi mathvariant='normal'>X</mi><mprescripts/><mi>Z</mi><mi>A</mi></mmultiscripts>
    <mo>→</mo><mmultiscripts><mi mathvariant='normal'>Y</mi><mprescripts/><mi>Z</mi><mi>A</mi></mmultiscripts></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy x bal alsó nagy z és bal felső nagy a; reakcióba lép, és keletkezik; nagy y bal alsó nagy z és bal felső nagy a")?;
  return Ok(());
}
// ---- Új tesztek a kémiai képletek módosításához (a tests/Languages/hu/chemistry.rs VÉGÉRE illesztendő) ----

#[test]
fn atomic_number_only() -> Result<()> {
  // Ha egy elemnek csak a rendszáma van megadva, kémiaként ismeri fel, ezért a vegyjelet betűzi
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "alsó index 11, nagy n a")?;
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "alsó index 11, nagy n a; egyenlő x")?;
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>12</mn><none/></mmultiscripts><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "Na bal alsó 12; egyenlő x")?;
  let expr = "<math><mmultiscripts><mi>C</mi><mn>2</mn><none/><mprescripts/><mn>6</mn><none/></mmultiscripts></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "6 alatt a 2")?;
  return Ok(());
}

#[test]
fn nuclides_in_nuclear_reaction() -> Result<()> {
  // Maghasadás és béta-bomlás: a részecskék töltés- és tömegszámmal a reakció részei
  let expr = "<math><mmultiscripts><mi>U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>Ba</mi><mprescripts/><mn>56</mn><mn>141</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>Kr</mi><mprescripts/><mn>36</mn><mn>92</mn></mmultiscripts><mo>+</mo>
      <mn>3</mn><mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "felső index 235, alsó index 92, nagy u; plusz, felső index 1, alsó index 0, n; reakcióba lép, és keletkezik; felső index 141, alsó index 56, nagy b a; plusz, felső index 92, alsó index 36, nagy k r; plusz, 3, felső index 1, alsó index 0, n")?;
  let expr = "<math><mmultiscripts><mi>C</mi><mprescripts/><mn>6</mn><mn>14</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>N</mi><mprescripts/><mn>7</mn><mn>14</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>β</mi><mprescripts/><mrow><mo>-</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "felső index 14, alsó index 6, nagy c; reakcióba lép, és keletkezik; felső index 14, alsó index 7, nagy n; plusz, felső index 0, alsó index negatív 1, béta")?;
  return Ok(());
}

#[test]
fn nuclides_with_antineutrino() -> Result<()> {
  // Az antineutrínó miatt a reakció egésze nem ismerhető fel, de az elemek a rendszámuk alapján igen
  let expr = "<math><mmultiscripts><mi>F</mi><mprescripts/><mn>9</mn><mn>20</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>Ne</mi><mprescripts/><mn>10</mn><mn>20</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>e</mi><mprescripts/><mrow><mo>-</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts><mo>+</mo>
      <mover><mi>ν</mi><mo>¯</mo></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "felső index 20, alsó index 9, nagy f; jobbra nyíl; felső index 20, alsó index 10, nagy n e; plusz, felső index 0, alsó index negatív 1, e; plusz nű felülvonás")?;
  return Ok(());
}

#[test]
fn oxidation_state_in_overscript() -> Result<()> {
  // Az oxidációs szám (0 vagy római szám) az elem fölött állhat; kémiaként ismeri fel, ezért a nyíl reakciót jelöl
  for electron in ["<mover><mi>e</mi><mo>¯</mo></mover>", "<mover><mi>e</mi><mo>-</mo></mover>"] {
    let expr = format!("<math><mover><mi>Al</mi><mn>0</mn></mover><mo>-</mo><mn>3</mn>{electron}<mo>→</mo>
      <mover><msup><mi>Al</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup><mi>III</mi></mover></math>");
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], &expr,
      "nagy a l; 0 felett, mínusz, 3 e, mínusz felett; reakcióba lép, és keletkezik; mennyiség nagy a l, felső index 3 plusz, III felett")?;
  }
  let expr = "<math><mn>2</mn><mover><mi>H</mi><mi>I</mi></mover><mo>+</mo><mn>2</mn><msup><mi>e</mi><mo>-</mo></msup><mo>→</mo>
      <mover><msub><mi>H</mi><mn>2</mn></msub><mn>0</mn></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "2 nagy h; nagy i felett, plusz, 2 e felső index mínusz; reakcióba lép, és keletkezik; mennyiség nagy h, alsó index 2, 0 felett")?;
  let expr = "<math><mover><mi>S</mi><mi>IV</mi></mover><mover><msub><mi>O</mi><mn>2</mn></msub><mrow><mo>-</mo><mi>II</mi></mrow></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy s; IV felett; mennyiség nagy o, alsó index 2, negatív II felett")?;
  let expr = "<math><mover><mi>P</mi><mn>0</mn></mover><mo>→</mo><mover><mi>P</mi><mi>I</mi></mover></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy p, 0 felett, jobbra nyíl, nagy p, nagy i felett")?;
  return Ok(());
}

#[test]
fn general_formula() -> Result<()> {
  // Az atomok számában változó is lehet; kémiaként ismeri fel, ezért az "OH" két elemként hangzik el
  let expr = "<math><msub><mi>C</mi><mi>n</mi></msub><msub><mi>H</mi><mrow><mn>2</mn><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msub><mi>OH</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy c, alsó index n, láthatatlan elválasztó; nagy h, alsó index 2 n plusz 1; láthatatlan elválasztó, nagy o; láthatatlan elválasztó, nagy h")?;
  let expr = "<math><msub><mi>Fe</mi><mrow><mn>1</mn><mo>-</mo><mi>x</mi></mrow></msub><mi>O</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy f e, alsó index 1 mínusz x; láthatatlan elválasztó, nagy o")?;
  let expr = "<math><msub><mi>C</mi><mi>n</mi></msub><msub><mi>H</mi><mi>n</mi></msub><mo>(</mo><mi>x</mi><mo>)</mo></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy c alsó index n; nagy h alsó index n; x")?;
  return Ok(());
}

#[test]
fn formula_in_expression() -> Result<()> {
  // A kifejezés egy részén lévő intent megmondja, hogy az a rész képlet, még ha a többi nem is kémia
  let expr = "<math><msub><mi>m</mi><mi intent=':chemical-formula'>NaCl</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "m alsó index, nagy n a; láthatatlan elválasztó, nagy c l, alsó index vége; egyenlő x")?;
  let expr = "<math><mi>x</mi><mo>+</mo><mi intent=':chemical-formula'>NaCl</mi><mo>+</mo><mi>y</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "x plusz, nagy n a; láthatatlan elválasztó, nagy c l; plusz y")?;
  let expr = "<math><mi>x</mi><mo>=</mo><mrow intent=':chemical-formula'><mi>O</mi><mo>=</mo><mi>C</mi><mo>=</mo><mi>O</mi></mrow></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "x egyenlő; nagy o, kettős kötés nagy c, kettős kötés nagy o")?;
  let expr = "<math><msub><mi>m</mi><mi intent=':chemical-formula'>Na</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium"), ("Chemistry", "Off")], expr,
    "m alsó index nagy n a, alsó index vége; egyenlő x")?;
  let expr = "<math><msub><mi>m</mi><mi>Na</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "m alsó index Na alsó index vége; egyenlő x")?;
  return Ok(());
}

#[test]
fn separated_formula_in_expression() -> Result<()> {
  // A kifejezés többi részétől elkülönülő képletet akkor is felismeri, ha a többi nem kémia
  let expr = "<math><msub><mi>E</mi><mi>NaCl</mi></msub><mo>=</mo><mn>3</mn></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy e alsó index nagy n a; láthatatlan elválasztó, nagy c l; egyenlő 3")?;
  let expr = "<math><msub><mi>M</mi><mrow><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></mrow></msub><mo>=</mo><mn>18</mn></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy m alsó index nagy h, alsó index 2, láthatatlan elválasztó, nagy o; egyenlő 18")?;
  let expr = "<math><mi>m</mi><mo>(</mo><mi>Na</mi><mi>Cl</mi><mo>)</mo><mo>=</mo><mn>5</mn></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "m; nyitott zárójel; nagy n a; láthatatlan elválasztó, nagy c l; zárt zárójel; egyenlő 5")?;
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>,</mo><mi>C</mi><msub><mi>O</mi><mn>2</mn></msub><mo>,</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy h, alsó index 2, nagy o; vessző; nagy c, nagy o, alsó index 2; vessző, x")?;
  let expr = "<math><mi>x</mi><mo>:</mo><msub><mi>Fe</mi><mn>2</mn></msub><msub><mi>O</mi><mn>3</mn></msub></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "x kettőspont, nagy f e, alsó index 2, nagy o, alsó index 3")?;
  return Ok(());
}

#[test]
fn separated_part_is_not_formula() -> Result<()> {
  // Az elkülönülés nem elég: ezek a részek vegyjelekből állnak, de nem kémia
  let expr = "<math><msub><mi>h</mi><mrow><mi>B</mi><mi>C</mi><mi>H</mi></mrow></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "h alsó index nagy b láthatatlan elválasztó, nagy c láthatatlan elválasztó, nagy h; egyenlő x")?;
  let expr = "<math><msub><mi>t</mi><mi>OFF</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "t alsó index OFF alsó index vége; egyenlő x")?;
  let expr = "<math><mi>P</mi><mo>(</mo><mi>B</mi><mi>C</mi><mo>)</mo><mo>=</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy p; nyitott zárójel, nagy b láthatatlan elválasztó, nagy c; zárt zárójel; egyenlő x")?;
  let expr = "<math><msub><mi>P</mi><mn>1</mn></msub><mo>,</mo><msub><mi>P</mi><mn>2</mn></msub><mo>,</mo><mi>x</mi></math>";
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "nagy p alsó index 1; vessző; nagy p alsó index 2; vessző, x")?;
  return Ok(());
}

#[test]
fn unit_in_nuclear_reaction() -> Result<()> {
  // A szám utáni "MeV" mértékegység, nem metil ("Me") és vanádium ("V"), akár van köztük szóköz, akár nincs.
  let reaction = "<mmultiscripts><mi>Po</mi><mprescripts/><mn>84</mn><mn>215</mn></mmultiscripts><mo>→</mo>
    <mmultiscripts><mi>Pb</mi><mprescripts/><mn>82</mn><mn>211</mn></mmultiscripts><mo>+</mo>
    <mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mo>+</mo><mn>7,4</mn>";
  let speech = "felső index 215, alsó index 84, nagy p o; reakcióba lép, és keletkezik; felső index 211, alsó index 82, nagy p b; plusz, felső index 4, alsó index 2, nagy h e; plusz, 7,4";
  test("hu", "SimpleSpeak", &format!("<math>{reaction}<mi>MeV</mi></math>"), &format!("{speech} mega-elektronvolt"))?;
  test("hu", "SimpleSpeak", &format!("<math>{reaction}<mspace width='0.167em'/><mi mathvariant='normal'>MeV</mi></math>"),
    &format!("{speech} mega-elektronvolt"))?;
  // A "keV" nem bontható elemekre, de korábban megakadályozta a reakció felismerését.
  test("hu", "SimpleSpeak", &format!("<math>{reaction}<mi>keV</mi></math>"), &format!("{speech} kiló-elektronvolt"))?;
  return Ok(());
}

#[test]
fn energy_in_reaction() -> Result<()> {
  // A reakcióban felszabaduló energia nem akadályozza a kémia felismerését, az egysége mértékegységként hangzik el.
  let expr = "<math><mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo>
    <mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>+</mo><mn>572</mn><mi>kJ</mi></math>";
  test("hu", "SimpleSpeak", expr,
    "2 nagy h, alsó index 2, plusz nagy o, alsó index 2; reakcióba lép, és keletkezik; 2, nagy h, alsó index 2, láthatatlan elválasztó, nagy o; plusz, 572 kiló-joule")?;
  return Ok(());
}

#[test]
fn unit_after_number_by_intent() -> Result<()> {
  // A ":unit" intent és az ismert egység a szám után mértékegység.
  test("hu", "SimpleSpeak", "<math><mn>2</mn><mi intent=':unit'>PF</mi></math>", "2 peta-farád")?;
  test("hu", "SimpleSpeak", "<math><mn>7,4</mn><mi>MeV</mi></math>", "7,4 mega-elektronvolt")?;
  return Ok(());
}

#[test]
fn elements_after_number() -> Result<()> {
  // Intent nélkül a "PF" és az "Mg" inkább elemek (a "2 Mg" nem megagramm).
  test("hu", "SimpleSpeak", "<math><mn>2</mn><mi>PF</mi></math>", "2, nagy p; láthatatlan elválasztó, nagy f")?;
  test("hu", "SimpleSpeak", "<math><mn>2</mn><mi>Mg</mi><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><mi>MgO</mi></math>",
    "2 nagy m g; plusz nagy o, alsó index 2; reakcióba lép, és keletkezik; 2, nagy m g; láthatatlan elválasztó, nagy o")?;
  return Ok(());
}

#[test]
fn unit_or_elements_after_number() -> Result<()> {
    // Az intent dönt: a "PF" foszfor és fluor, vagy petafarad. Intent nélkül a vegyjelek a valószínűbbek.
    test("hu", "SimpleSpeak", "<math><mn>2</mn><mi>PF</mi></math>", "2, nagy p; láthatatlan elválasztó, nagy f")?;
    test("hu", "SimpleSpeak", "<math><mn>2</mn><mi intent=':unit'>PF</mi></math>", "2 peta-farád")?;
    test("hu", "SimpleSpeak", "<math><mn>7.4</mn><mi>MeV</mi></math>", "7,4 mega-elektronvolt")?;
    test("hu", "SimpleSpeak", "<math><mn>2</mn><mi>Mg</mi><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><mi>MgO</mi></math>",
        "2 nagy m g; plusz nagy o, alsó index 2; reakcióba lép, és keletkezik; 2, nagy m g; láthatatlan elválasztó, nagy o")?;
    return Ok(());
}
