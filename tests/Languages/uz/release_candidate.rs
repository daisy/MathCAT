use crate::common::test;
use anyhow::Result;

// The apply operator makes a matching Leibniz quotient a derivative. A product or mismatched orders retain their original fraction.
#[test]
fn applied_leibniz_notation_preserves_order_and_function_scope() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>&#x2061;</mo><mrow><mo>(</mo><mi>y</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><mo>+</mo><mn>2</mn></math>"#,
        "hosila, funksiya qavs ochildi igrek plus bir qavs yopildi oʻzgaruvchi iks hosila oxiri plus ikki",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mo>&#x2061;</mo><mi>y</mi></math>"#,
        "hosila, funksiya igrek oʻzgaruvchi iks tartibi ikki hosila oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>×</mo><mi>y</mi></math>"#,
        "kasr, surati de maxraji de koʻpaytirish iks kasr oxiri koʻpaytirish igrek",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mo>&#x2061;</mo><mi>y</mi></math>"#,
        "kasr, surati de kvadrati maxraji de koʻpaytirish iks kubi kasr oxiri argumenti igrek",
    );
}

// Authored silence suppresses the calculus labels while a spoken mixed partial identifies each variable and its own order.
#[test]
fn silent_calculus_intents_only_read_the_authored_children() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="definite-integral:silent($a,$b,$f,$x)"><mn arg="a">0</mn><mn arg="b">1</mn><mi arg="f">y</mi><mi arg="x">x</mi></mrow></math>"#,
        "nol bir igrek iks",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="derivative:silent($f,$x,$n)"><mi arg="f">y</mi><mi arg="x">x</mi><mn arg="n">2</mn></mrow></math>"#,
        "igrek iks ikki",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="partial-derivative($f,$x,$n,$y,$m)"><mi arg="f">f</mi><mi arg="x">x</mi><mn arg="n">2</mn><mi arg="y">y</mi><mn arg="m">1</mn></mrow></math>"#,
        "xususiy hosila, funksiya ef oʻzgaruvchi iks tartibi ikki oʻzgaruvchi igrek tartibi bir xususiy hosila oxiri",
    );
}

// The steps of a long division are said with their columns (the shared elementary math rules); a missing result is not said.
#[test]
fn elementary_division_identifies_only_a_confirmed_remainder() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mlongdiv><mn>7</mn><mn>52</mn><mn>369</mn><msgroup position="1"><mn>35</mn><msline length="2"/><mn>19</mn></msgroup><mn>14</mn><msline length="2"/><mn>5</mn></mlongdiv></math>"#,
        "ustun shaklida boʻlish, 369, boʻlish 7, teng, 52; hisoblash qadamlari; 7 karra, oʻnliklar ustunida 5 teng oʻnliklar ustunida 35; birliklar ustunida 369, minus, oʻnliklar ustunida 35 teng oʻnliklar ustunida 1; keyingi qadam: 7 karra, birliklar ustunida 2 teng 14; oʻnliklar ustunida 19, minus, birliklar ustunida 14 teng birliklar ustunida 5, boʻlish oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mlongdiv><mn>3</mn><mn>1</mn><mn>5</mn><mn>3</mn><msline/><msrow><mn>2</mn><mn>0</mn></msrow></mlongdiv></math>"#,
        "ustun shaklida boʻlish, 5, boʻlish 3, teng, 1; hisoblash qadamlari; 3 karra, birliklar ustunida 1 teng 3; birliklar ustunida 5, minus, birliklar ustunida 3 teng birliklar ustunida 2, boʻlish oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mlongdiv><mn>3</mn><none/><mn>15</mn></mlongdiv></math>"#,
        "ustun shaklida boʻlish 15 boʻlish 3, boʻlish oxiri",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mlongdiv><mn>3</mn><mn>1</mn><mn>15</mn><mn>3</mn><msline/><mn>2</mn></mlongdiv></math>"#,
        "ustun shaklida boʻlish, 15, boʻlish 3, teng, 1; hisoblash qadamlari; 3 karra, birliklar ustunida 1 teng 3; birliklar ustunida 15, minus, birliklar ustunida 3 teng birliklar ustunida 2, boʻlish oxiri",
    );
}

// A crossed-out slot without a replacement and a replacement with crossout canceled have distinct columns and speech.
#[test]
fn elementary_carries_distinguish_padding_from_crossed_digits() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mstack><mscarries position="1"><mscarry><mn>1</mn></mscarry><none/></mscarries><mn>178</mn><msrow><mo>+</mo><mn>27</mn></msrow><msline/><mn>205</mn></mstack></math>"#,
        "ustun shaklida qoʻshish; yuzliklar ustuniga 1 oʻtkazilgan; 178, plus, 27, teng; 205; hisob oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mstack><mscarries crossout="updiagonalstrike"><mscarry><none/></mscarry><mscarry crossout="none"><mn>1</mn></mscarry></mscarries><mn>23</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>16</mn></mstack></math>"#,
        "ustun shaklida ayirish; oʻnliklar ustunida ustidan chizilgan, birliklar ustuniga 1 oʻtkazilgan, 23, minus, 7, teng; 16; hisob oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mstack><mn>12</mn><msrow/><msline/><mn>12</mn></mstack></math>"#,
        "ustun shaklidagi hisob 12, teng; 12; sonlar oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mstack><mn>1</mn><msrow><mtext>izoh</mtext></msrow><msline/><mn>1</mn></mstack></math>"#,
        "ustun shaklidagi hisob 1 izoh, teng; 1; sonlar oxiri",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mstack><mn>123456</mn><msrow><mo>+</mo><mn>14</mn></msrow><msline/><mn>123470</mn></mstack></math>"#,
        "ustun shaklida qoʻshish; 123456, plus, 14, teng; 123470; hisob oxiri",
    );
}

// Literal fractions, roots, and combined scripts delimit the operands. An enclosure can announce both strikes and its border.
#[test]
fn literal_notation_preserves_script_and_enclosure_boundaries() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent=":literal"><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow></math>"#,
        "kasr, surati bir maxraji ikki kasr oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent=":literal"><mroot><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot></mrow></math>"#,
        "kub ildiz iks plus bir ildiz oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><msubsup intent=":literal"><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>"#,
        "iks quyi indeks i yuqori indeks ikki indekslar oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mn intent=":literal">-12</mn></math>"#,
        "minus oʻn ikki",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><menclose notation="box"><mrow/></menclose></math>"#,
        "ramka ichida boʻsh katak ajratilgan ifoda oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><menclose notation="roundedbox top northeastarrow"><mi>x</mi></menclose></math>"#,
        "tepasida chiziq oʻng yuqoriga yoʻnalgan strelka burchaklari yumaloq ramka ichida iks ajratilgan ifoda oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><menclose notation="northeastsouthwestarrow horizontalstrike verticalstrike"><mi>x</mi></menclose></math>"#,
        "yotiq chiziq bilan ustidan chizilgan tik chiziq bilan ustidan chizilgan oʻng yuqoridan chap pastgacha ikki uchli strelka iks ajratilgan ifoda oxiri",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><menclose notation="box updiagonalstrike downdiagonalstrike"><mi>x</mi></menclose></math>"#,
        "ikkala diagonal boʻylab ustidan chizilgan ramka ichida iks ajratilgan ifoda oxiri",
    );
}

// The ordinary superscript announces its role. A prime keeps its glyph reading after the lower index ends.
#[test]
fn pseudo_superscripts_preserve_the_lower_index_boundary() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><msubsup><mi>x</mi><mi>i</mi><mo>+</mo></msubsup></math>"#,
        "iks quyi indeks i indeks oxiri yuqori indeks plus",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><msubsup><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow><mo>′</mo></msubsup></math>"#,
        "iks quyi indeks i plus bir indeks oxiri shtrix",
    );
}

// An identity or diagonal matrix can be reconstructed from the spoken cells. A row label stays separate from its values.
#[test]
fn matrix_rows_and_labels_remain_separately_audible() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#,
        "matritsa ikki satr ikki ustun birinchi satr bir keyingi katak nol ikkinchi satr nol keyingi katak bir matritsa oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#,
        "matritsa ikki satr ikki ustun birinchi satr ikki keyingi katak nol ikkinchi satr nol keyingi katak uch matritsa oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mtable><mlabeledtr><mtd><mtext>A</mtext></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mlabeledtr></mtable></math>"#,
        "jadval bir satr ikki ustun birinchi satr yorligʻi bosh harf a, satr qiymatlari ikki, keyingi katak uch jadval oxiri",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mn>2</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#,
        "matritsa bir satr bir ustun birinchi satr ikki matritsa oxiri",
    );
}

// A currency token authored as a unit reuses the currency map. Unit rates and products preserve their operations.
#[test]
fn applied_units_and_currency_preserve_the_values_and_grouping() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mfrac><mi intent=":unit">km</mi><mi intent=":unit">h</mi></mfrac></math>"#,
        "kilometr taqsim soat",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mn>5</mn><mrow intent=":unit"><mo>(</mo><mi intent=":unit">m</mi><mo>·</mo><mi intent=":unit">s</mi><mo>)</mo></mrow></math>"#,
        "besh qavs ochildi metr koʻpaytirish sekund qavs yopildi",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mn>5</mn><mi intent=":unit">$</mi></math>"#,
        "besh dollar",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mn>2</mn><mo>×</mo><mn>3</mn><mi intent=":unit">m</mi></math>"#,
        "ikki koʻpaytirish uch metr",
    );
}

// Chemical intent reads a bond, a state, an arrow, and the two isotope numbers. The generic equivalence operator stays mathematical.
#[test]
fn inferred_chemistry_preserves_states_bonds_and_nuclide_roles() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>(</mo><mi>l</mi><mo>)</mo></mrow></math>"#,
        "vodorod quyi indeks ikki vergul kislorod vergul suyuq holatda",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow> <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi> <mo>=</mo> <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub> </mrow></math>"#,
        "vodorod quyi indeks ikki vergul uglerod qoʻsh bogʻ uglerod vergul vodorod quyi indeks ikki",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><mi>N</mi><mo>≡</mo><mi>N</mi></mrow></math>"#,
        "bosh harf en bosh harf enga aynan teng",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></mrow></math>"#,
        "vodorod quyi indeks ikki plus kislorod quyi indeks ikki reaksiyada hosil boʻladi vodorod quyi indeks ikki vergul kislorod",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mmultiscripts><mi>U</mi><mprescripts/><mn>92</mn><mn>238</mn></mmultiscripts></math>"#,
        "uran massa soni ikki yuz oʻttiz sakkiz atom raqami toʻqson ikki",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="chemistry-concentration($c)"><mi arg="c">c</mi></mrow></math>"#,
        "konsentratsiya se",
    );
}

// Authored operators preserve their operands and inferred function powers, sums and indices retain their boundaries.
#[test]
fn authored_intents_and_inferred_roles_preserve_scope() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="negative:prefix($a)"><mi arg="a">x</mi></mrow></math>"#,
        "minus iks",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow intent="cardinality:function($a)"><mi arg="a">x</mi></mrow></math>"#,
        "elementlar soni iks",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><msub><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub><mo>+</mo><mn>2</mn></math>"#,
        "iks indeks i plus bir indeks oxiri plus ikki",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>x</mi></math>"#,
        "yigʻindi quyi chegara i birga teng yuqori chegara en chegaralar oxiri ifoda iks yigʻindi oxiri",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><msup><mi>sin</mi><mn>2</mn></msup><mo>&#x2061;</mo><mi>x</mi></math>"#,
        "sinus kvadrati argumenti iks",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mn>2</mn><mfrac><mn>1</mn><mn>3</mn></mfrac></math>"#,
        "ikki butun uchdan bir",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><ms>hello</ms></math>"#,
        "matn hello matn oxiri",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mrow><mspace width="10pt"/></mrow></math>"#,
        "",
    );
}

// Each newly covered symbol is audible between operands, including all four orientation and normal-factor variants.
#[test]
fn uncommon_unicode_operators_are_audible_and_distinct() -> Result<()> {
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>℈</mo><mi>b</mi></math>"#,
        "a skripul belgisi be",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>∹</mo><mi>b</mi></math>"#,
        "a ortiqcha miqdor belgisi be",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>⊺</mo><mi>b</mi></math>"#,
        "a interkalat belgisi be",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>⋉</mo><mi>b</mi></math>"#,
        "a chap omili normal yarim toʻgʻri koʻpaytma be",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>⋊</mo><mi>b</mi></math>"#,
        "a oʻng omili normal yarim toʻgʻri koʻpaytma be",
    )?;
    test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>⋋</mo><mi>b</mi></math>"#,
        "a chap yarim toʻgʻri koʻpaytma be",
    )?;
    return test(
        "uz",
        "SimpleSpeak",
        r#"<math><mi>a</mi><mo>⋌</mo><mi>b</mi></math>"#,
        "a oʻng yarim toʻgʻri koʻpaytma be",
    );
}
