/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

#[test]
fn salt() -> Result<()> {
  let expr = "<math><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap n eigh, cap c l")?;
  return Ok(());

}

#[test]
fn water() -> Result<()> {
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>";
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "cap h, 2 cap o")?;
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "cap h, sub 2 cap o")?;
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "cap h, subscript 2, cap o")?;
  return Ok(());

}

#[test]
fn carbon() -> Result<()> {
  let expr = "<math><mi>C</mi></math>";     // not enough to trigger recognition
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap c")?;
  return Ok(());

}

#[test]
fn sulfate() -> Result<()> {
  let expr = "<math><mrow><msup>
          <mrow><mo>[</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
          <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
      </msup></mrow></math>";
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "open bracket, cap s, cap o, sub 4; close bracket super 2 minus")?;
  return Ok(());

}

#[test]
fn aluminum_sulfate() -> Result<()> {
  let expr = "<math><mrow><msub><mi>Al</mi><mn>2</mn></msub>
          <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub></mrow></math>";
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "cap eigh l, 2, open cap s, cap o, 4, close 3")?;
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "cap eigh l, sub 2; open paren, cap s, cap o, sub 4; close paren sub 3")?;
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "cap eigh l, subscript 2; open paren, cap s, cap o, subscript 4; close paren subscript 3")?;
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
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "cap c, cap h, 3 single bond cap c, cap h, 2 single bond cap o, cap h")?;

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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], 
    expr, "open bracket, cap c l, cap o, 2, close bracket plus; \
                          open bracket, cap c l, cap o, 4, close bracket minus")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], 
    expr, "open bracket, cap c l, cap o, sub 2; close bracket super plus; \
                          open bracket, cap c l, cap o, sub 4; close bracket super minus")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], 
    expr, "open bracket, cap c l, cap o, subscript 2; close bracket superscript plus; \
                          open bracket, cap c l, cap o, subscript 4; close bracket superscript minus")?;
                          return Ok(());

}


#[test]
fn ethylene_with_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>=</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap h, 2 cap c, double bond cap c, cap h, 2")?;
  return Ok(());

}

#[test]
fn ferric_chloride_aq() -> Result<()> {
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>aq</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap f e, cap c l, 3 aqueous")?;
  return Ok(());

  }

#[test]
fn ferric_chloride_ac() -> Result<()> {
  // "(ac)" is the Spanish/Portuguese abbreviation for "aqueous" (#971)
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>ac</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap f e, cap c l, 3 aqueous")?;
  return Ok(());
}

#[test]
fn hydrochloric_acid_split_ac() -> Result<()> {
  let expr = "<math><mi>H</mi><mi>Cl</mi><mo>(</mo><mi>a</mi><mi>c</mi><mo>)</mo></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap h, cap c l, aqueous")?;
  return Ok(());
}

#[test]
fn ethylene_with_colon_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>::</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap h, 2 cap c, double bond cap c, cap h, 2")?;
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
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, cap c; forms, 14, 7, cap n; plus 0, negative 1, e")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "super 14, sub 6, cap c; reacts to form; super 14, sub 7, cap n; plus super 0, sub negative 1, e")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "superscript 14, subscript 6, cap c; reacts to form; superscript 14, subscript 7, cap n; plus, superscript 0, subscript negative 1, e")?;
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
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
    "super 14, sub 6, cap c; reacts to form; super 14, sub 6 plus 1, cap n; plus super 0, sub negative 1, e")?;
  return Ok(());

}

#[test]
fn sulfate_empty_prescripts() -> Result<()> {
  let expr = "<math><mn>2</mn><mi>S</mi><mmultiscripts><mi>O</mi><mn>4</mn><mrow><mn>2</mn><mo>&#x2212;</mo></mrow><mprescripts/></mmultiscripts></math>";
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "2, cap s; cap o, sub 4, super 2 minus")?;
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
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Terse")], expr,
      "14, 6, cap c; forms, 14, 7, cap n; plus 0, negative 1, e")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
      "super 14, sub 6, cap c; reacts to form; super 14, sub 7, cap n; plus super 0, sub negative 1, e")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr,
      "superscript 14, subscript 6, cap c; reacts to form; superscript 14, subscript 7, cap n; plus, superscript 0, subscript negative 1, e")?;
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
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
        "2, cap h, cap c l; plus 2 cap n eigh; reacts to form; 2, cap n eigh, cap c l; plus cap h, subscript 2")?;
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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "cap s; cap o, 4, 2 plus")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap s; cap o, sub 4, super 2 plus")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "cap s; cap o, subscript 4, superscript 2 plus")?;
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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2, cap h, cap c l, aqueous; plus, 2, cap n eigh, solid; forms; 2, cap n eigh, cap c l, aqueous; plus, cap h, 2, gas")?;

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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "cap h, 2, gas; plus; cap i, 2, gas; is in equilibrium with; 2, cap h, cap i, gas")?;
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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "cap f e, 2; cap f e, 3; cap o, 4")?;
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
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")],
      expr, "2, cap s, cap o, 2; plus cap o, 2; is in equilibrium with; 2, cap s, cap o, 3")?;
      return Ok(());

}



#[test]
fn chemistry_intent_on_child_of_math() -> Result<()> {
  // the chemistry intent may be on the one child of math (the whole expression) instead of on math itself;
  // either way, the expression is chemistry ("cap c, 2 cap q", not the math "cap c 2, cap q")
  let formula_on_math = r#"<math intent=":chemical-formula"><mrow><msub><mi>C</mi><mn>2</mn></msub><mi>Q</mi></mrow></math>"#;
  let formula_on_child = r#"<math><mrow intent=":chemical-formula"><msub><mi>C</mi><mn>2</mn></msub><mi>Q</mi></mrow></math>"#;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], formula_on_math, "cap c, 2 cap q")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], formula_on_child, "cap c, 2 cap q")?;
  // the same for an equation: its arrow is "forms", not "right arrow"
  let equation_on_math = r#"<math intent=":chemical-equation"><mrow><mi>A</mi><mo>+</mo><mi>B</mi><mo>→</mo><mi>Q</mi></mrow></math>"#;
  let equation_on_child = r#"<math><mrow intent=":chemical-equation"><mi>A</mi><mo>+</mo><mi>B</mi><mo>→</mo><mi>Q</mi></mrow></math>"#;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], equation_on_math, "cap eigh plus cap b; forms cap q")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], equation_on_child, "cap eigh plus cap b; forms cap q")?;
  return Ok(());
}

#[test]
fn oxidation_state_then_subscript() -> Result<()> {
  // an oxidation state and then a subscript are two pairs of scripts (as MathJax makes for mhchem's Fe^{III}_2);
  // the roman numeral is still a number, not the letters I I I
  let expr = r#"<math><mrow>
      <mmultiscripts><mi mathvariant="normal">Fe</mi><none/><mi>III</mi><mn>2</mn><none/></mmultiscripts>
      <mmultiscripts><mi mathvariant="normal">O</mi><mn>3</mn><none/></mmultiscripts>
    </mrow></math>"#;
  test("en", "SimpleSpeak", expr, "cap f e, super 3; sub 2; cap o, sub 3")?;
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
  // <=> is U+1F8D1 (both harpoons long), <=>> U+1F8D2 (the upper, rightwards one long), <<=> U+1F8D3 (the lower one long)
  test("en", "SimpleSpeak", &ammonia_with(EQUILIBRIUM), "cap n, sub 2 plus 3 cap h, sub 2; is in equilibrium with; 2, cap n, cap h, sub 3")?;
  test("en", "SimpleSpeak", &ammonia_with(BIASED_RIGHT), "cap n, sub 2 plus 3 cap h, sub 2; is in equilibrium biased to the right with; 2, cap n, cap h, sub 3")?;
  test("en", "SimpleSpeak", &ammonia_with(BIASED_LEFT), "cap n, sub 2 plus 3 cap h, sub 2; is in equilibrium biased to the left with; 2, cap n, cap h, sub 3")?;
  return Ok(());
}

/// Issue #1313: the intent rules recognize ⇋ ⥂ ⥄ as chemical arrows, but the speech rule had no words for them and
/// fell through to the arrow's (nonexistent) children, so the whole equation failed to speak. ⇄ ⇆ ⥃, which
/// src/chemistry.rs also treats as equilibrium arrows, are now recognized too. ⇋ ⇄ ⇆ read like ⇌, ⥂ like 🣒,
/// ⥄ ⥃ like 🣓, and any other chemical arrow (here ↿) is spoken as the character instead of failing.
#[test]
fn equilibrium_arrows_without_words() -> Result<()> {
  let reaction = |arrow: &str| format!("<math><mrow><mn>2</mn><mi>H</mi><mi>Cl</mi><mo>+</mo><mn>2</mn><mtext>Na</mtext>\
      <mo>{arrow}</mo><mn>2</mn><mtext>Na</mtext><mi>Cl</mi><mo>+</mo><msub><mi>H</mi><mn>2</mn></msub></mrow></math>");
  for (arrow, words) in [
    ("⇋", "is in equilibrium with"),
    ("⇄", "is in equilibrium with"),
    ("⇆", "is in equilibrium with"),
    ("⥂", "is in equilibrium biased to the right with"),
    ("⥄", "is in equilibrium biased to the left with"),
    ("⥃", "is in equilibrium biased to the left with"),
    ("↿", "up harpoon left"),
  ] {
    let expected = format!("2, cap h, cap c l; plus 2 cap n eigh; {words}; 2, cap n eigh, cap c l; plus cap h, sub 2");
    test("en", "ClearSpeak", &reaction(arrow), &expected)?;
  }
  return Ok(());
}

#[test]
fn state_in_subscript() -> Result<()> {
  // A state in a subscript is recognized as a state, as it is on the baseline ("cap f e, solid").
  // The subscript can also have the number of atoms in it.
  let expr = "<math><msub><mi>Fe</mi><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap f e, sub solid")?;
  let expr = "<math><mi>Ca</mi><mi>C</mi><msub><mi>O</mi><mrow><mn>3</mn><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap c eigh, cap c; cap o, sub 3 solid")?;
  return Ok(());
}

#[test]
fn charge_in_overscript() -> Result<()> {
  // A charge can be written over an element. It is recognized as chemistry, so the arrow is read as a reaction.
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mo>→</mo><mover><mi>Na</mi><mo>+</mo></mover><mo>+</mo><mover><mi>Cl</mi><mo>-</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap n eigh, cap c l; reacts to form; cap n eigh, with plus above, plus cap c l, with minus above")?;
  // the same with "−" (U+2212), which is canonicalized to an overbar
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mo>→</mo><mover><mi>Na</mi><mo>+</mo></mover><mo>+</mo><mover><mi>Cl</mi><mo>−</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap n eigh, cap c l; reacts to form; cap n eigh, with plus above, plus cap c l, with minus above")?;
  // If it is known to be chemistry, a bar is a charge. Otherwise, it is a bar.
  let expr = "<math intent=':chemical-formula'><mover><mi>F</mi><mo>¯</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap f, with minus above")?;
  let expr = "<math intent=':chemical-formula'><mover><mrow><mi>O</mi><mi>H</mi></mrow><mo>−</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "quantity cap o, cap h, with minus above")?;
  let expr = "<math><mover><mi>F</mi><mo>¯</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap f bar")?;
  // "x" isn't an element
  let expr = "<math><mover><mi>x</mi><mo>+</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "x with plus above")?;
  // means, not chemistry, even though "P" and "V" are elements
  let expr = "<math><mover><mi>P</mi><mo>¯</mo></mover><mover><mi>V</mi><mo>¯</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap p bar, cap v bar")?;
  // a line segment, not carbon monoxide
  let expr = "<math><mover><mrow><mi>C</mi><mi>O</mi></mrow><mo>¯</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "line segment cap c cap o")?;
  return Ok(());
}

#[test]
fn oxidation_state_in_overscript() -> Result<()> {
  // An oxidation state (0 or a roman numeral) can be over an element. It is recognized as chemistry, so the arrow is read as a reaction.
  // The electrons can have the minus sign over them or as a superscript.
  for electron in ["<mover><mi>e</mi><mo>¯</mo></mover>", "<mover><mi>e</mi><mo>-</mo></mover>"] {
    let expr = format!("<math><mover><mi>Al</mi><mn>0</mn></mover><mo>-</mo><mn>3</mn>{electron}<mo>→</mo>
      <mover><msup><mi>Al</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup><mi>III</mi></mover></math>");
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], &expr,
      "cap eigh l, with 0 above, minus 3 e with minus above; reacts to form, quantity cap eigh l, super 3 plus with III above")?;
  }
  let expr = "<math><mn>2</mn><mover><mi>H</mi><mi>I</mi></mover><mo>+</mo><mn>2</mn><msup><mi>e</mi><mo>-</mo></msup><mo>→</mo>
      <mover><msub><mi>H</mi><mn>2</mn></msub><mn>0</mn></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "2 cap h, with cap i above, plus 2 e super minus; reacts to form, quantity cap h, sub 2 with 0 above")?;
  // "IV" and "II" aren't split into the elements "I" and "V", etc.
  let expr = "<math><mover><mi>S</mi><mi>IV</mi></mover><mover><msub><mi>O</mi><mn>2</mn></msub><mrow><mo>-</mo><mi>II</mi></mrow></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap s, with IV above; quantity cap o, sub 2 with negative II above")?;
  // labels, not oxidation states, even though "P" is an element
  let expr = "<math><mover><mi>P</mi><mn>0</mn></mover><mo>→</mo><mover><mi>P</mi><mi>I</mi></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap p with 0 above, right arrow cap p with cap i above")?;
  return Ok(());
}

#[test]
fn atomic_number_only() -> Result<()> {
  // An element that only has its atomic number is recognized as chemistry, so its letters are spelled ("Na" isn't spoken as a word)
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "sub 11, cap n eigh")?;
  // the element is still recognized if the whole expression isn't chemistry
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "sub 11, cap n eigh; is equal to x")?;
  // the atomic number is wrong
  let expr = "<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>12</mn><none/></mmultiscripts><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "Na pre sub 12, is equal to x")?;
  // the number of combinations, even though carbon's atomic number is 6
  let expr = "<math><mmultiscripts><mi>C</mi><mn>2</mn><none/><mprescripts/><mn>6</mn><none/></mmultiscripts></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "6 choose 2")?;
  return Ok(());
}

#[test]
fn nuclides_in_nuclear_reaction() -> Result<()> {
  // Nuclear fission: a neutron with its charge and mass number is part of the reaction, so all of it is recognized as chemistry
  let expr = "<math><mmultiscripts><mi>U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>Ba</mi><mprescripts/><mn>56</mn><mn>141</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>Kr</mi><mprescripts/><mn>36</mn><mn>92</mn></mmultiscripts><mo>+</mo>
      <mn>3</mn><mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "super 235, sub 92, cap u; plus super 1, sub 0, n; reacts to form; super 141, sub 56, cap b eigh; \
     plus super 92, sub 36, cap k r; plus, 3 super 1, sub 0, n")?;
  // Beta decay: the particle is written as "β" instead of "e"
  let expr = "<math><mmultiscripts><mi>C</mi><mprescripts/><mn>6</mn><mn>14</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>N</mi><mprescripts/><mn>7</mn><mn>14</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>β</mi><mprescripts/><mrow><mo>-</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "super 14, sub 6, cap c; reacts to form; super 14, sub 7, cap n; plus, super 0, sub negative 1, beta")?;
  // The antineutrino keeps the whole reaction from being recognized,
  // but the elements are still recognized because each has the right atomic number ("Ne" isn't spoken as a word)
  let expr = "<math><mmultiscripts><mi>F</mi><mprescripts/><mn>9</mn><mn>20</mn></mmultiscripts><mo>→</mo>
      <mmultiscripts><mi>Ne</mi><mprescripts/><mn>10</mn><mn>20</mn></mmultiscripts><mo>+</mo>
      <mmultiscripts><mi>e</mi><mprescripts/><mrow><mo>-</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts><mo>+</mo>
      <mover><mi>ν</mi><mo>¯</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "super 20, sub 9, cap f; right arrow; super 20, sub 10, cap n e; plus super 0, sub negative 1, e, plus nu bar")?;
  return Ok(());
}

#[test]
fn general_formula() -> Result<()> {
  // The number of atoms has a variable in it. It is recognized as chemistry, so "OH" is spelled as two elements.
  let expr = "<math><msub><mi>C</mi><mi>n</mi></msub><msub><mi>H</mi><mrow><mn>2</mn><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msub><mi>OH</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap c, sub n, cap h, sub 2 n plus 1; cap o, cap h")?;
  // not only for organic compounds
  let expr = "<math><msub><mi>Fe</mi><mrow><mn>1</mn><mo>-</mo><mi>x</mi></mrow></msub><mi>O</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap f e, sub 1 minus x, cap o")?;
  // coefficients and functions, even though "C" and "H" are elements
  let expr = "<math><msub><mi>C</mi><mi>n</mi></msub><msub><mi>H</mi><mi>n</mi></msub><mo>(</mo><mi>x</mi><mo>)</mo></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap c sub n; cap h sub n, of x")?;
  return Ok(());
}

#[test]
fn formula_in_expression() -> Result<()> {
  // An intent on part of an expression says that the part is a formula even if the rest isn't chemistry
  let expr = "<math><msub><mi>m</mi><mi intent=':chemical-formula'>NaCl</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "m sub, cap n eigh, cap c l, end sub; is equal to x")?;
  let expr = "<math><mi>x</mi><mo>+</mo><mi intent=':chemical-formula'>NaCl</mi><mo>+</mo><mi>y</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "x plus, cap n eigh, cap c l; plus y")?;
  let expr = "<math><mi>x</mi><mo>=</mo><mrow intent=':chemical-formula'><mi>O</mi><mo>=</mo><mi>C</mi><mo>=</mo><mi>O</mi></mrow></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "x is equal to; cap o, double bond cap c, double bond cap o")?;
  // The intent is also used if recognizing chemistry is turned off
  let expr = "<math><msub><mi>m</mi><mi intent=':chemical-formula'>Na</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium"), ("Chemistry", "Off")], expr, "m sub cap n eigh, end sub; is equal to x")?;
  // Without the intent, there is no way to know that this is sodium
  let expr = "<math><msub><mi>m</mi><mi>Na</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "m sub Na end sub; is equal to x")?;
  return Ok(());
}

#[test]
fn separated_formula_in_expression() -> Result<()> {
  // A formula that is separated from the rest of the expression is recognized even if the rest isn't chemistry
  // subscripts
  let expr = "<math><msub><mi>E</mi><mi>NaCl</mi></msub><mo>=</mo><mn>3</mn></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap e sub cap n eigh, cap c l; is equal to 3")?;
  let expr = "<math><msub><mi>M</mi><mrow><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></mrow></msub><mo>=</mo><mn>18</mn></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap m sub cap h, sub 2 cap o; is equal to 18")?;
  // parentheses
  let expr = "<math><mi>m</mi><mo>(</mo><mi>Na</mi><mi>Cl</mi><mo>)</mo><mo>=</mo><mn>5</mn></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "m, open paren, cap n eigh, cap c l; close paren; is equal to 5")?;
  // punctuation
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>,</mo><mi>C</mi><msub><mi>O</mi><mn>2</mn></msub><mo>,</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap h, sub 2 cap o; comma; cap c, cap o, sub 2; comma, x")?;
  let expr = "<math><mi>x</mi><mo>:</mo><msub><mi>Fe</mi><mn>2</mn></msub><msub><mi>O</mi><mn>3</mn></msub></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "x colon, cap f e, sub 2 cap o, sub 3")?;
  return Ok(());
}

#[test]
fn separated_part_is_not_formula() -> Result<()> {
  // Being separated isn't enough: these parts are made of the symbols of elements, but they aren't chemistry
  // the height of a triangle: no two-letter element and no script
  let expr = "<math><msub><mi>h</mi><mrow><mi>B</mi><mi>C</mi><mi>H</mi></mrow></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "h sub cap b cap c cap h; is equal to x")?;
  // a word
  let expr = "<math><msub><mi>t</mi><mi>OFF</mi></msub><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "t sub OFF end sub; is equal to x")?;
  // events
  let expr = "<math><mi>P</mi><mo>(</mo><mi>B</mi><mi>C</mi><mo>)</mo><mo>=</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap p, open paren cap b cap c, close paren; is equal to x")?;
  // points
  let expr = "<math><msub><mi>P</mi><mn>1</mn></msub><mo>,</mo><msub><mi>P</mi><mn>2</mn></msub><mo>,</mo><mi>x</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap p sub 1; comma, cap p sub 2; comma, x")?;
  return Ok(());
}

#[test]
fn elements_in_unmarked_notation() -> Result<()> {
  // All the elements in a chemical formula are marked as elements, even if they are in notation that isn't recognized as chemistry.
  // Otherwise, "Cl" is spoken as a word.
  let expr = "<math intent=':chemical-formula'><mi>K</mi><mover><mi>Cl</mi><mo>··</mo></mover></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap k, cap c l, with ·· above")?;
  // the notation can be all of the formula, and the letters can be separate
  let expr = "<math intent=':chemical-formula'><munder><mrow><mi>N</mi><mi>a</mi></mrow><mi>x</mi></munder></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap n eigh, with x below")?;
  return Ok(());
}

#[test]
fn elements_in_scripts() -> Result<()> {
  // Only the base can have elements in it: the "Pt" in the subscript is spoken as a word, not as an element
  let expr = "<math intent=':chemical-formula'><mi>K</mi><msub><mi>Fe</mi><mi>Pt</mi></msub></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap k, cap f e, sub Pt")?;
  return Ok(());
}

#[test]
fn formulas_on_arrows() -> Result<()> {
  // What is over or under an arrow can be a formula, so its elements are marked.
  // A catalyst's elements don't need to be on the right side
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mover><mo>→</mo><mi>Pt</mi></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap n eigh, cap c l; reacts to form with cap p t, above; cap n eigh, cap c l")?;
  // a reactant that is only over the arrow
  let expr = "<math><mi>Na</mi><mover><mo>→</mo><msub><mi>Cl</mi><mn>2</mn></msub></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap n eigh; reacts to form with cap c l, sub 2 above; cap n eigh, cap c l")?;
  // a word isn't an element
  let expr = "<math><mi>Na</mi><mi>Cl</mi><mover><mo>→</mo><mi>heat</mi></mover><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap n eigh, cap c l; reacts to form with heat above; cap n eigh, cap c l")?;
  return Ok(());
}

#[test]
fn labeled_equilibrium_arrow() -> Result<()> {
  // The equilibrium phrase already ends with "with", and the label is spoken as "with ... above".
  // A label must not make that "with with". The same is true under the arrow, and for an arrow biased to one side.
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <mover><mo>⇌</mo><mi>Pt</mi></mover><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("en", "SimpleSpeak", expr, "cap h, sub 2 plus cap i, sub 2; is in equilibrium with cap p t, above; 2, cap h, cap i")?;
  let expr = "<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <munder><mo>⇌</mo><mi>Pt</mi></munder><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("en", "SimpleSpeak", expr, "cap h, sub 2 plus cap i, sub 2; is in equilibrium with cap p t, below; 2, cap h, cap i")?;
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>I</mi><mn>2</mn></msub>
    <mover><mo>⥂</mo><mi>Pt</mi></mover><mn>2</mn><mi>H</mi><mi>I</mi></math>";
  test("en", "SimpleSpeak", expr,
    "cap h, sub 2 plus cap i, sub 2; is in equilibrium biased to the right with cap p t, above; 2, cap h, cap i")?;
  return Ok(());
}

#[test]
fn msubsup_in_formula() -> Result<()> {
  // A superscript in a formula is a charge or an oxidation number, not a power ("raised to the 2 minus power")
  let expr = "<math intent=':chemical-formula'><mi>S</mi><msubsup><mi>O</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap s; cap o, sub 4, super 2 minus")?;
  test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "cap s; cap o, subscript 4, superscript 2 minus")?;
  // the script words are also used in a language that has its own rules for formulas
  test_prefs("uz", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "oltingugurt vergul kislorod quyi indeks toʻrt zaryad ikki minus")?;
  let expr = "<math intent=':chemical-formula'><msubsup><mi>Fe</mi><mi>P</mi><mi>V</mi></msubsup></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "cap f e, sub cap p, super cap v")?;
  return Ok(());
}

#[test]
fn bonds_with_labeled_arrow() -> Result<()> {
  // "-" and "=" are bonds in an equation even if its arrow has something over it, and "=" is a double bond after "CH" as it is after "CH₂".
  let expr = "<math><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>-</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub>
    <mover><mo>→</mo><mi>Pt</mi></mover><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>-</mo><mi>C</mi><mi>H</mi><mo>=</mo>
    <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap c, cap h, sub 3 single bond cap c, cap h, sub 3; reacts to form with cap p t, above; cap c, cap h, sub 3 single bond cap c, cap h, double bond cap c, cap h, sub 2")?;
  return Ok(());
}

#[test]
fn unmarked_operators_in_equation() -> Result<()> {
  // The intent says that this is a chemical equation, so "→" is a reaction arrow even though the letters in the scripts aren't numbers.
  let expr = "<math intent=':chemical-equation'><mmultiscripts><mi mathvariant='normal'>X</mi><mprescripts/><mi>Z</mi><mi>A</mi></mmultiscripts>
    <mo>→</mo><mmultiscripts><mi mathvariant='normal'>Y</mi><mprescripts/><mi>Z</mi><mi>A</mi></mmultiscripts></math>";
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
    "cap x pre sub cap z and pre super cap eigh; reacts to form, cap y pre sub cap z and pre super cap eigh")?;
  return Ok(());
}

#[test]
fn unit_in_nuclear_reaction() -> Result<()> {
  // "MeV" after a number is a unit, not methyl ("Me") and vanadium ("V"), whether or not the number and unit have a space between them.
  let reaction = "<mmultiscripts><mi>Po</mi><mprescripts/><mn>84</mn><mn>215</mn></mmultiscripts><mo>→</mo>
    <mmultiscripts><mi>Pb</mi><mprescripts/><mn>82</mn><mn>211</mn></mmultiscripts><mo>+</mo>
    <mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mo>+</mo><mn>7.4</mn>";
  let speech = "super 215, sub 84, cap p o; reacts to form; super 211, sub 82, cap p b; plus super 4, sub 2, cap h e; plus, 7.4";
  test("en", "SimpleSpeak", &format!("<math>{reaction}<mi>MeV</mi></math>"), &format!("{speech} mega-electronvolts"))?;
  test("en", "SimpleSpeak", &format!("<math>{reaction}<mspace width='0.167em'/><mi mathvariant='normal'>MeV</mi></math>"),
    &format!("{speech} mega-electronvolts"))?;
  // "keV" can't be split into elements, but it kept the reaction from being recognized.
  test("en", "SimpleSpeak", &format!("<math>{reaction}<mi>keV</mi></math>"), &format!("{speech} kilo-electronvolts"))?;
  return Ok(());
}

#[test]
fn energy_in_reaction() -> Result<()> {
  // The energy that a reaction gives off doesn't keep it from being recognized as chemistry, and its unit is read as a unit.
  let expr = "<math><mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo>
    <mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>+</mo><mn>572</mn><mi>kJ</mi></math>";
  test("en", "SimpleSpeak", expr,
    "2 cap h, sub 2, plus cap o, sub 2; reacts to form; 2, cap h, sub 2 cap o; plus, 572 kilo-joules")?;
  return Ok(());
}

#[test]
fn unit_or_elements_after_number() -> Result<()> {
  // The intent decides: "PF" is either phosphorus and fluorine or petafarads. Without it, elements are more likely ("2 Mg" isn't megagrams).
  test("en", "SimpleSpeak", "<math><mn>2</mn><mi>PF</mi></math>", "2, cap p, cap f")?;
  test("en", "SimpleSpeak", "<math><mn>2</mn><mi intent=':unit'>PF</mi></math>", "2 peta-farads")?;
  test("en", "SimpleSpeak", "<math><mn>7.4</mn><mi>MeV</mi></math>", "7.4 mega-electronvolts")?;
  test("en", "SimpleSpeak", "<math><mn>2</mn><mi>Mg</mi><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><mi>MgO</mi></math>",
    "2 cap m g; plus cap o, sub 2; reacts to form, 2, cap m g, cap o")?;
  return Ok(());
}
