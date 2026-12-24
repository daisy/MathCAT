/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

#[test]
fn salt() -> Result<()> {
  let expr = "<math><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο n a; κεφαλαίο c l")?;
  return Ok(());

}

#[test]
fn water() -> Result<()> {
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>";
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο h, 2, κεφαλαίο o")?;
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "κεφαλαίο h, κάτω 2, κεφαλαίο o")?;
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "κεφαλαίο h, κάτω δείκτης 2; κεφαλαίο o")?;
  return Ok(());

}

#[test]
fn carbon() -> Result<()> {
  let expr = "<math><mi>C</mi></math>";     // not enough to trigger recognition
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο c")?;
  return Ok(());

}

#[test]
fn sulfate() -> Result<()> {
  let expr = "<math><mrow><msup>
          <mrow><mo>[</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
          <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
      </msup></mrow></math>";
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "ανοίγει αγκύλη; κεφαλαίο s; κεφαλαίο o, κάτω 4; κλείνει αγκύλη άνω 2 μείον")?;
  return Ok(());

}

#[test]
fn aluminum_sulfate() -> Result<()> {
  let expr = "<math><mrow><msub><mi>Al</mi><mn>2</mn></msub>
          <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub></mrow></math>";
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο A l, 2; άνοιγμα, κεφαλαίο s; κεφαλαίο o, 4; κλείσιμο 3")?;
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "κεφαλαίο A l, κάτω 2; ανοίγει παρένθεση; κεφαλαίο s; κεφαλαίο o, κάτω 4; κλείνει παρένθεση κάτω 3")?;
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "κεφαλαίο A l, κάτω δείκτης 2; ανοίγει παρένθεση; κεφαλαίο s; κεφαλαίο o, κάτω δείκτης 4; κλείνει παρένθεση κάτω δείκτης 3")?;
  return Ok(());

}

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
  test_prefs("el", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο c; κεφαλαίο h, 3, απλός δεσμός, κεφαλαίο c; κεφαλαίο h, 2, απλός δεσμός, κεφαλαίο o; κεφαλαίο h")?;

  return Ok(());

}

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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], 
    expr, "ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, 2; κλείνει αγκύλη συν; \
                          ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, 4; κλείνει αγκύλη μείον")?;
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Medium")], 
    expr, "ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, κάτω 2; κλείνει αγκύλη άνω συν; \
                          ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, κάτω 4; κλείνει αγκύλη άνω μείον")?;
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Verbose")], 
    expr, "ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, κάτω δείκτης 2; κλείνει αγκύλη άνω δείκτης συν; \
                          ανοίγει αγκύλη; κεφαλαίο c l; κεφαλαίο o, κάτω δείκτης 4; κλείνει αγκύλη άνω δείκτης μείον")?;
                          return Ok(());

}


#[test]
fn ethylene_with_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>=</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο h, 2, κεφαλαίο c; διπλός δεσμός, κεφαλαίο c; κεφαλαίο h, 2")?;
  return Ok(());

}

#[test]
fn ferric_chloride_aq() -> Result<()> {
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>aq</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο f e; κεφαλαίο c l, 3, υδατικό")?;
  return Ok(());

  }

#[test]
fn ethylene_with_colon_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>::</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο h, 2, κεφαλαίο c; διπλός δεσμός, κεφαλαίο c; κεφαλαίο h, 2")?;
  return Ok(());

}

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
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, κεφαλαίο c; σχηματίζουν; 14, 7, κεφαλαίο n; συν 0, μείον 1, e")?;
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "άνω 14, κάτω 6, κεφαλαίο c; αντιδρούν για να σχηματίσουν; άνω 14, κάτω 7, κεφαλαίο n; συν, άνω 0, κάτω μείον 1, e")?;
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "άνω δείκτης 14, κάτω δείκτης 6, κεφαλαίο c; αντιδρούν για να σχηματίσουν; άνω δείκτης 14, κάτω δείκτης 7, κεφαλαίο n; συν, άνω δείκτης 0, κάτω δείκτης μείον 1, e")?;
      return Ok(());

}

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
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, κεφαλαίο c; σχηματίζουν; 14, 7, κεφαλαίο n; συν 0, μείον 1, e")?;
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "άνω 14, κάτω 6, κεφαλαίο c; αντιδρούν για να σχηματίσουν; άνω 14, κάτω 7, κεφαλαίο n; συν, άνω 0, κάτω μείον 1, e")?;
    test_prefs("el", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "άνω δείκτης 14, κάτω δείκτης 6, κεφαλαίο c; αντιδρούν για να σχηματίσουν; άνω δείκτης 14, κάτω δείκτης 7, κεφαλαίο n; συν, άνω δείκτης 0, κάτω δείκτης μείον 1, e")?;
      return Ok(());

}

#[test]
fn hcl_na_yields() -> Result<()> {
    let expr = "<math> <mrow>
      <mn>2</mn><mi>H</mi><mi>Cl</mi><mo>+</mo><mn>2</mn><mtext>Na</mtext>
      <mo>&#x2192;</mo>
      <mn>2</mn><mtext>Na</mtext><mi>Cl</mi><mo>+</mo>
      <msub> <mi>H</mi> <mn>2</mn> </msub>
      </mrow>
    </math>";
    test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
        "2, κεφαλαίο h; κεφαλαίο c l; συν, 2 κεφαλαίο n a; αντιδρούν για να σχηματίσουν; 2, κεφαλαίο n a; κεφαλαίο c l; συν, κεφαλαίο h, κάτω δείκτης 2")?;
        return Ok(());

}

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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "κεφαλαίο s; κεφαλαίο o, 4, 2 συν")?;
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "κεφαλαίο s; κεφαλαίο o, κάτω 4, άνω 2 συν")?;
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "κεφαλαίο s; κεφαλαίο o, κάτω δείκτης 4, άνω δείκτης 2 συν")?;
  return Ok(());

}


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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2; κεφαλαίο h; κεφαλαίο c l; υδατικό; συν, 2, κεφαλαίο n a; στερεό; σχηματίζουν; 2; κεφαλαίο n a; κεφαλαίο c l; υδατικό; συν, κεφαλαίο h, 2; αέριο")?;

      return Ok(());

}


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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "κεφαλαίο h, 2; αέριο; συν; κεφαλαίο i, 2; αέριο; είναι σε ισορροπία με, 2; κεφαλαίο h; κεφαλαίο i; αέριο")?;
      return Ok(());

}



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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "κεφαλαίο f e, 2; κεφαλαίο f e, 3; κεφαλαίο o, 4")?;
      return Ok(());

}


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
  test_prefs("el", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2, κεφαλαίο s; κεφαλαίο o, 2; συν; κεφαλαίο o, 2; είναι σε ισορροπία με, 2, κεφαλαίο s; κεφαλαίο o, 3")?;
      return Ok(());

}

/// N₂ + 3H₂, the arrow, 2NH₃
fn ammonia_with(arrow: &str) -> String {
    return format!(r#"<math><mrow><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><mn>3</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub>{arrow}<mn>2</mn><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></mrow></math>"#);
}

/// MathJax 3's MathML for mhchem's arrows, which have no character of their own in MathJax 3: a long harpoon is an mrow
/// of the harpoon and a "-". `<<=>`'s short upper harpoon has a `\vphantom{-}` before it, which canonicalization removes.
const EQUILIBRIUM: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_RIGHT: &str = r#"<mover><mo>↽</mo><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>"#;
const BIASED_LEFT: &str = r#"<mover><mrow><mo>↽</mo><mo>-</mo></mrow><mrow><mpadded width="0"><mphantom><mo>-</mo></mphantom></mpadded><mo>⇀</mo></mrow></mover>"#;

#[test]
fn mhchem_mathjax3_equilibrium_arrows() -> Result<()> {
  // equilibrium, biased to the right (U+1F8D2), and biased to the left (U+1F8D3) each have their own words
  test("el", "SimpleSpeak", &ammonia_with(EQUILIBRIUM), "κεφαλαίο n, κάτω 2, συν; 3 κεφαλαίο h, κάτω 2; είναι σε ισορροπία με, 2, κεφαλαίο n; κεφαλαίο h, κάτω 3")?;
  test("el", "SimpleSpeak", &ammonia_with(BIASED_RIGHT), "κεφαλαίο n, κάτω 2, συν, 3 κεφαλαίο h, κάτω 2; είναι σε ισορροπία μετατοπισμένη προς τα δεξιά με το; 2, κεφαλαίο n; κεφαλαίο h, κάτω 3")?;
  test("el", "SimpleSpeak", &ammonia_with(BIASED_LEFT), "κεφαλαίο n, κάτω 2, συν; 3 κεφαλαίο h, κάτω 2; είναι σε ισορροπία μετατοπισμένη προς τα αριστερά με το; 2, κεφαλαίο n; κεφαλαίο h, κάτω 3")?;
  return Ok(());
}
