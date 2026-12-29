// Japanese math braille tests: numbers, letters, operators, parentheses, fractions, roots and scripts.
// The rules are in 数学・情報処理点字表記解説 2019年版 (Braille Authority of Japan).
// The expressions are our own; the expected braille follows the rules in that book.
use crate::common::*;
use anyhow::Result;

fn test_japanese_braille(mathml: &str, expected: &str) -> Result<()> {
    return test_braille("Japanese", mathml, expected);
}

// Numbers: numeric indicator dots 3456, decimal point dot 2, digit grouping dot 3. No math indicator before a number.
#[test]
fn numbers_01() -> Result<()> {
    // 7
    return test_japanese_braille(r#"<math><mn>7</mn></math>"#, "⠼⠛");
}

#[test]
fn numbers_02() -> Result<()> {
    // 60
    return test_japanese_braille(r#"<math><mn>60</mn></math>"#, "⠼⠋⠚");
}

#[test]
fn numbers_03() -> Result<()> {
    // 2048
    return test_japanese_braille(r#"<math><mn>2048</mn></math>"#, "⠼⠃⠚⠙⠓");
}

#[test]
fn numbers_04() -> Result<()> {
    // 0.5
    return test_japanese_braille(r#"<math><mn>0.5</mn></math>"#, "⠼⠚⠂⠑");
}

#[test]
fn numbers_05() -> Result<()> {
    // 12.75
    return test_japanese_braille(r#"<math><mn>12.75</mn></math>"#, "⠼⠁⠃⠂⠛⠑");
}

#[test]
fn numbers_06() -> Result<()> {
    // .4
    return test_japanese_braille(r#"<math><mn>.4</mn></math>"#, "⠼⠂⠙");
}

#[test]
fn numbers_07() -> Result<()> {
    // 1,500
    return test_japanese_braille(r#"<math><mn>1,500</mn></math>"#, "⠼⠁⠄⠑⠚⠚");
}

#[test]
fn numbers_08() -> Result<()> {
    // 3,200,000
    return test_japanese_braille(r#"<math><mn>3,200,000</mn></math>"#, "⠼⠉⠄⠃⠚⠚⠄⠚⠚⠚");
}

#[test]
fn numbers_09() -> Result<()> {
    // 4,096.5
    return test_japanese_braille(r#"<math><mn>4,096.5</mn></math>"#, "⠼⠙⠄⠚⠊⠋⠂⠑");
}

// Letters: the math indicator (dots 56) starts an expression. Capitals take dot 6, one letter at a time. Greek takes dot 4 or dots 46.
#[test]
fn letters_01() -> Result<()> {
    // y
    return test_japanese_braille(r#"<math><mi>y</mi></math>"#, "⠰⠽");
}

#[test]
fn letters_02() -> Result<()> {
    // p
    return test_japanese_braille(r#"<math><mi>p</mi></math>"#, "⠰⠏");
}

#[test]
fn letters_03() -> Result<()> {
    // B
    return test_japanese_braille(r#"<math><mi>B</mi></math>"#, "⠰⠠⠃");
}

#[test]
fn letters_04() -> Result<()> {
    // PQ
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠠⠟");
}

#[test]
fn letters_05() -> Result<()> {
    // aBc
    return test_japanese_braille(r#"<math><mrow><mi>a</mi><mi>B</mi><mi>c</mi></mrow></math>"#, "⠰⠁⠠⠃⠉");
}

#[test]
fn letters_06() -> Result<()> {
    // \gamma
    return test_japanese_braille(r#"<math><mi>γ</mi></math>"#, "⠰⠈⠛");
}

#[test]
fn letters_07() -> Result<()> {
    // \omega
    return test_japanese_braille(r#"<math><mi>ω</mi></math>"#, "⠰⠈⠺");
}

#[test]
fn letters_08() -> Result<()> {
    // \Omega
    return test_japanese_braille(r#"<math><mi>Ω</mi></math>"#, "⠰⠨⠺");
}

#[test]
fn letters_09() -> Result<()> {
    // \lambda
    return test_japanese_braille(r#"<math><mi>λ</mi></math>"#, "⠰⠈⠇");
}

#[test]
fn letters_10() -> Result<()> {
    // k\theta
    return test_japanese_braille(r#"<math><mrow><mi>k</mi><mi>θ</mi></mrow></math>"#, "⠰⠅⠈⠹");
}

#[test]
fn letters_11() -> Result<()> {
    // \Sigma
    return test_japanese_braille(r#"<math><mi>Σ</mi></math>"#, "⠰⠨⠎");
}

// A lowercase a-j after a number needs dots 56, because it would be read as a digit. Other letters do not.
#[test]
fn letters_after_numbers_01() -> Result<()> {
    // 5a
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><mi>a</mi></mrow></math>"#, "⠼⠑⠰⠁");
}

#[test]
fn letters_after_numbers_02() -> Result<()> {
    // 6j
    return test_japanese_braille(r#"<math><mrow><mn>6</mn><mi>j</mi></mrow></math>"#, "⠼⠋⠰⠚");
}

#[test]
fn letters_after_numbers_03() -> Result<()> {
    // 8k
    return test_japanese_braille(r#"<math><mrow><mn>8</mn><mi>k</mi></mrow></math>"#, "⠼⠓⠅");
}

#[test]
fn letters_after_numbers_04() -> Result<()> {
    // 9z
    return test_japanese_braille(r#"<math><mrow><mn>9</mn><mi>z</mi></mrow></math>"#, "⠼⠊⠵");
}

#[test]
fn letters_after_numbers_05() -> Result<()> {
    // 3bc
    return test_japanese_braille(r#"<math><mrow><mn>3</mn><mi>b</mi><mi>c</mi></mrow></math>"#, "⠼⠉⠰⠃⠉");
}

#[test]
fn letters_after_numbers_06() -> Result<()> {
    // 4xa
    return test_japanese_braille(r#"<math><mrow><mn>4</mn><mi>x</mi><mi>a</mi></mrow></math>"#, "⠼⠙⠭⠁");
}

#[test]
fn letters_after_numbers_07() -> Result<()> {
    // 2D
    return test_japanese_braille(r#"<math><mrow><mn>2</mn><mi>D</mi></mrow></math>"#, "⠼⠃⠠⠙");
}

#[test]
fn letters_after_numbers_08() -> Result<()> {
    // 7J
    return test_japanese_braille(r#"<math><mrow><mn>7</mn><mi>J</mi></mrow></math>"#, "⠼⠛⠠⠚");
}

#[test]
fn letters_after_numbers_09() -> Result<()> {
    // 6\beta
    return test_japanese_braille(r#"<math><mrow><mn>6</mn><mi>β</mi></mrow></math>"#, "⠼⠋⠈⠃");
}

#[test]
fn letters_after_numbers_10() -> Result<()> {
    // 1.5h
    return test_japanese_braille(r#"<math><mrow><mn>1.5</mn><mi>h</mi></mrow></math>"#, "⠼⠁⠂⠑⠰⠓");
}

#[test]
fn letters_after_numbers_11() -> Result<()> {
    // 10e+7f
    return test_japanese_braille(r#"<math><mrow><mn>10</mn><mi>e</mi><mo>+</mo><mn>7</mn><mi>f</mi></mrow></math>"#, "⠼⠁⠚⠰⠑⠢⠼⠛⠰⠋");
}

#[test]
fn letters_after_numbers_12() -> Result<()> {
    // 3m+4n
    return test_japanese_braille(r#"<math><mrow><mn>3</mn><mi>m</mi><mo>+</mo><mn>4</mn><mi>n</mi></mrow></math>"#, "⠼⠉⠍⠢⠼⠙⠝");
}

// Operators and relations are written without spaces.
#[test]
fn operators_01() -> Result<()> {
    // 6+7
    return test_japanese_braille(r#"<math><mrow><mn>6</mn><mo>+</mo><mn>7</mn></mrow></math>"#, "⠼⠋⠢⠼⠛");
}

#[test]
fn operators_02() -> Result<()> {
    // 9-4
    return test_japanese_braille(r#"<math><mrow><mn>9</mn><mo>−</mo><mn>4</mn></mrow></math>"#, "⠼⠊⠔⠼⠙");
}

#[test]
fn operators_03() -> Result<()> {
    // x+8
    return test_japanese_braille(r#"<math><mrow><mi>x</mi><mo>+</mo><mn>8</mn></mrow></math>"#, "⠰⠭⠢⠼⠓");
}

#[test]
fn operators_04() -> Result<()> {
    // 8\times5
    return test_japanese_braille(r#"<math><mrow><mn>8</mn><mo>×</mo><mn>5</mn></mrow></math>"#, "⠼⠓⠡⠼⠑");
}

#[test]
fn operators_05() -> Result<()> {
    // m\times n
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>×</mo><mi>n</mi></mrow></math>"#, "⠰⠍⠡⠝");
}

#[test]
fn operators_06() -> Result<()> {
    // 20\div4
    return test_japanese_braille(r#"<math><mrow><mn>20</mn><mo>÷</mo><mn>4</mn></mrow></math>"#, "⠼⠃⠚⠌⠌⠼⠙");
}

#[test]
fn operators_07() -> Result<()> {
    // p\cdot q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>⋅</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠄⠟");
}

#[test]
fn operators_08() -> Result<()> {
    // 4:9
    return test_japanese_braille(r#"<math><mrow><mn>4</mn><mo>:</mo><mn>9</mn></mrow></math>"#, "⠼⠙⠐⠂⠼⠊");
}

#[test]
fn operators_09() -> Result<()> {
    // p\pm3
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>±</mo><mn>3</mn></mrow></math>"#, "⠰⠏⠢⠔⠼⠉");
}

#[test]
fn operators_10() -> Result<()> {
    // r\mp s
    return test_japanese_braille(r#"<math><mrow><mi>r</mi><mo>∓</mo><mi>s</mi></mrow></math>"#, "⠰⠗⠔⠢⠎");
}

#[test]
fn operators_11() -> Result<()> {
    // -7
    return test_japanese_braille(r#"<math><mrow><mo>−</mo><mn>7</mn></mrow></math>"#, "⠰⠔⠼⠛");
}

#[test]
fn operators_12() -> Result<()> {
    // -k
    return test_japanese_braille(r#"<math><mrow><mo>−</mo><mi>k</mi></mrow></math>"#, "⠰⠔⠅");
}

#[test]
fn operators_13() -> Result<()> {
    // -5+2
    return test_japanese_braille(r#"<math><mrow><mo>−</mo><mn>5</mn><mo>+</mo><mn>2</mn></mrow></math>"#, "⠰⠔⠼⠑⠢⠼⠃");
}

#[test]
fn operators_14() -> Result<()> {
    // u=v
    return test_japanese_braille(r#"<math><mrow><mi>u</mi><mo>=</mo><mi>v</mi></mrow></math>"#, "⠰⠥⠒⠒⠧");
}

#[test]
fn operators_15() -> Result<()> {
    // t>6
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>&gt;</mo><mn>6</mn></mrow></math>"#, "⠰⠞⠢⠢⠼⠋");
}

#[test]
fn operators_16() -> Result<()> {
    // t<11
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>&lt;</mo><mn>11</mn></mrow></math>"#, "⠰⠞⠔⠔⠼⠁⠁");
}

#[test]
fn operators_17() -> Result<()> {
    // k\ge0
    return test_japanese_braille(r#"<math><mrow><mi>k</mi><mo>≧</mo><mn>0</mn></mrow></math>"#, "⠰⠅⠲⠲⠼⠚");
}

#[test]
fn operators_18() -> Result<()> {
    // k\le9
    return test_japanese_braille(r#"<math><mrow><mi>k</mi><mo>≦</mo><mn>9</mn></mrow></math>"#, "⠰⠅⠖⠖⠼⠊");
}

#[test]
fn operators_19() -> Result<()> {
    // m\ne n
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>≠</mo><mi>n</mi></mrow></math>"#, "⠰⠍⠨⠒⠝");
}

#[test]
fn operators_20() -> Result<()> {
    // w\approx2.6
    return test_japanese_braille(r#"<math><mrow><mi>w</mi><mo>≒</mo><mn>2.6</mn></mrow></math>"#, "⠰⠺⠐⠒⠼⠃⠂⠋");
}

#[test]
fn operators_21() -> Result<()> {
    // p\equiv q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>≡</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠶⠶⠟");
}

#[test]
fn operators_22() -> Result<()> {
    // 0<r<1
    return test_japanese_braille(r#"<math><mrow><mn>0</mn><mo>&lt;</mo><mi>r</mi><mo>&lt;</mo><mn>1</mn></mrow></math>"#, "⠼⠚⠔⠔⠗⠔⠔⠼⠁");
}

#[test]
fn operators_23() -> Result<()> {
    // 7-3=4
    return test_japanese_braille(r#"<math><mrow><mn>7</mn><mo>−</mo><mn>3</mn><mo>=</mo><mn>4</mn></mrow></math>"#, "⠼⠛⠔⠼⠉⠒⠒⠼⠙");
}

#[test]
fn operators_24() -> Result<()> {
    // -m-n
    return test_japanese_braille(r#"<math><mrow><mo>−</mo><mi>m</mi><mo>−</mo><mi>n</mi></mrow></math>"#, "⠰⠔⠍⠔⠝");
}

#[test]
fn operators_25() -> Result<()> {
    // 15=3\times5
    return test_japanese_braille(r#"<math><mrow><mn>15</mn><mo>=</mo><mn>3</mn><mo>×</mo><mn>5</mn></mrow></math>"#, "⠼⠁⠑⠒⠒⠼⠉⠡⠼⠑");
}

#[test]
fn operators_26() -> Result<()> {
    // a-b-c
    return test_japanese_braille(r#"<math><mrow><mi>a</mi><mo>−</mo><mi>b</mi><mo>−</mo><mi>c</mi></mrow></math>"#, "⠰⠁⠔⠃⠔⠉");
}

#[test]
fn operators_27() -> Result<()> {
    // x-y=y-z
    return test_japanese_braille(r#"<math><mrow><mi>x</mi><mo>−</mo><mi>y</mi><mo>=</mo><mi>y</mi><mo>−</mo><mi>z</mi></mrow></math>"#, "⠰⠭⠔⠽⠒⠒⠽⠔⠵");
}

// Parentheses, braces and brackets.
#[test]
fn parentheses_01() -> Result<()> {
    // (p+q)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>p</mi><mo>+</mo><mi>q</mi><mo>)</mo></mrow></math>"#, "⠰⠦⠏⠢⠟⠴");
}

#[test]
fn parentheses_02() -> Result<()> {
    // 5(x-4)
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><mo>(</mo><mi>x</mi><mo>−</mo><mn>4</mn><mo>)</mo></mrow></math>"#, "⠼⠑⠦⠭⠔⠼⠙⠴");
}

#[test]
fn parentheses_03() -> Result<()> {
    // (2h+k)(m-3)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mn>2</mn><mi>h</mi><mo>+</mo><mi>k</mi><mo>)</mo><mo>(</mo><mi>m</mi><mo>−</mo><mn>3</mn><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠃⠰⠓⠢⠅⠴⠦⠍⠔⠼⠉⠴");
}

#[test]
fn parentheses_04() -> Result<()> {
    // ((r-s)+t)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mo>(</mo><mi>r</mi><mo>−</mo><mi>s</mi><mo>)</mo><mo>+</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠦⠦⠗⠔⠎⠴⠢⠞⠴");
}

#[test]
fn parentheses_05() -> Result<()> {
    // \lb u-(v+2)\rb
    return test_japanese_braille(r#"<math><mrow><mo>{</mo><mi>u</mi><mo>−</mo><mo>(</mo><mi>v</mi><mo>+</mo><mn>2</mn><mo>)</mo><mo>}</mo></mrow></math>"#, "⠰⠠⠣⠥⠔⠦⠧⠢⠼⠃⠴⠜⠄");
}

#[test]
fn parentheses_06() -> Result<()> {
    // [7+\lb3-(1-k)\rb]
    return test_japanese_braille(r#"<math><mrow><mo>[</mo><mn>7</mn><mo>+</mo><mo>{</mo><mn>3</mn><mo>−</mo><mo>(</mo><mn>1</mn><mo>−</mo><mi>k</mi><mo>)</mo><mo>}</mo><mo>]</mo></mrow></math>"#, "⠰⠠⠷⠼⠛⠢⠠⠣⠼⠉⠔⠦⠼⠁⠔⠅⠴⠜⠄⠾⠄");
}

#[test]
fn parentheses_07() -> Result<()> {
    // (-9)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mo>−</mo><mn>9</mn><mo>)</mo></mrow></math>"#, "⠰⠦⠔⠼⠊⠴");
}

#[test]
fn parentheses_08() -> Result<()> {
    // 6-(-8)
    return test_japanese_braille(r#"<math><mrow><mn>6</mn><mo>−</mo><mo>(</mo><mo>−</mo><mn>8</mn><mo>)</mo></mrow></math>"#, "⠼⠋⠔⠦⠔⠼⠓⠴");
}

#[test]
fn parentheses_09() -> Result<()> {
    // (3a)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mn>3</mn><mi>a</mi><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠉⠰⠁⠴");
}

#[test]
fn parentheses_10() -> Result<()> {
    // (4,6)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠙⠂⠀⠼⠋⠴");
}

#[test]
fn parentheses_11() -> Result<()> {
    // \lb5,7,9\rb
    return test_japanese_braille(r#"<math><mrow><mo>{</mo><mn>5</mn><mo>,</mo><mn>7</mn><mo>,</mo><mn>9</mn><mo>}</mo></mrow></math>"#, "⠰⠠⠣⠼⠑⠂⠀⠼⠛⠂⠀⠼⠊⠜⠄");
}

// Fractions are always enclosed: dots 12356, numerator, dots 34, denominator, dots 23456.
#[test]
fn fractions_01() -> Result<()> {
    // \frac{3}{7}
    return test_japanese_braille(r#"<math><mfrac><mn>3</mn><mn>7</mn></mfrac></math>"#, "⠰⠷⠼⠉⠌⠼⠛⠾");
}

#[test]
fn fractions_02() -> Result<()> {
    // \frac{p}{q}
    return test_japanese_braille(r#"<math><mfrac><mi>p</mi><mi>q</mi></mfrac></math>"#, "⠰⠷⠏⠌⠟⠾");
}

#[test]
fn fractions_03() -> Result<()> {
    // \frac{-2}{5}
    return test_japanese_braille(r#"<math><mfrac><mrow><mo>−</mo><mn>2</mn></mrow><mn>5</mn></mfrac></math>"#, "⠰⠷⠔⠼⠃⠌⠼⠑⠾");
}

#[test]
fn fractions_04() -> Result<()> {
    // -\frac{4}{9}
    return test_japanese_braille(r#"<math><mrow><mo>−</mo><mfrac><mn>4</mn><mn>9</mn></mfrac></mrow></math>"#, "⠰⠔⠷⠼⠙⠌⠼⠊⠾");
}

#[test]
fn fractions_05() -> Result<()> {
    // 5\frac{2}{3}
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><mfrac><mn>2</mn><mn>3</mn></mfrac></mrow></math>"#, "⠼⠑⠷⠼⠃⠌⠼⠉⠾");
}

#[test]
fn fractions_06() -> Result<()> {
    // \frac{k-1}{k+2}
    return test_japanese_braille(r#"<math><mfrac><mrow><mi>k</mi><mo>−</mo><mn>1</mn></mrow><mrow><mi>k</mi><mo>+</mo><mn>2</mn></mrow></mfrac></math>"#, "⠰⠷⠅⠔⠼⠁⠌⠅⠢⠼⠃⠾");
}

#[test]
fn fractions_07() -> Result<()> {
    // \frac{7m}{8n}
    return test_japanese_braille(r#"<math><mfrac><mrow><mn>7</mn><mi>m</mi></mrow><mrow><mn>8</mn><mi>n</mi></mrow></mfrac></math>"#, "⠰⠷⠼⠛⠍⠌⠼⠓⠝⠾");
}

#[test]
fn fractions_08() -> Result<()> {
    // \frac{2}{3}a
    return test_japanese_braille(r#"<math><mrow><mfrac><mn>2</mn><mn>3</mn></mfrac><mi>a</mi></mrow></math>"#, "⠰⠷⠼⠃⠌⠼⠉⠾⠁");
}

#[test]
fn fractions_09() -> Result<()> {
    // 4\times\frac{1}{6}
    return test_japanese_braille(r#"<math><mrow><mn>4</mn><mo>×</mo><mfrac><mn>1</mn><mn>6</mn></mfrac></mrow></math>"#, "⠼⠙⠡⠷⠼⠁⠌⠼⠋⠾");
}

#[test]
fn fractions_10() -> Result<()> {
    // \frac{u}{v}+\frac{v}{u}
    return test_japanese_braille(r#"<math><mrow><mfrac><mi>u</mi><mi>v</mi></mfrac><mo>+</mo><mfrac><mi>v</mi><mi>u</mi></mfrac></mrow></math>"#, "⠰⠷⠥⠌⠧⠾⠢⠷⠧⠌⠥⠾");
}

#[test]
fn fractions_11() -> Result<()> {
    // \frac{(m-n)}{6}
    return test_japanese_braille(r#"<math><mfrac><mrow><mo>(</mo><mi>m</mi><mo>−</mo><mi>n</mi><mo>)</mo></mrow><mn>6</mn></mfrac></math>"#, "⠰⠷⠦⠍⠔⠝⠴⠌⠼⠋⠾");
}

#[test]
fn fractions_12() -> Result<()> {
    // \frac{1}{1-\frac{1}{r}}
    return test_japanese_braille(r#"<math><mfrac><mn>1</mn><mrow><mn>1</mn><mo>−</mo><mfrac><mn>1</mn><mi>r</mi></mfrac></mrow></mfrac></math>"#, "⠰⠷⠼⠁⠌⠼⠁⠔⠷⠼⠁⠌⠗⠾⠾");
}

#[test]
fn fractions_13() -> Result<()> {
    // \frac{\frac{p}{q}}{\frac{s}{t}}
    return test_japanese_braille(r#"<math><mfrac><mfrac><mi>p</mi><mi>q</mi></mfrac><mfrac><mi>s</mi><mi>t</mi></mfrac></mfrac></math>"#, "⠰⠷⠷⠏⠌⠟⠾⠌⠷⠎⠌⠞⠾⠾");
}

#[test]
fn fractions_14() -> Result<()> {
    // \frac{0.3}{1.2}
    return test_japanese_braille(r#"<math><mfrac><mn>0.3</mn><mn>1.2</mn></mfrac></math>"#, "⠰⠷⠼⠚⠂⠉⠌⠼⠁⠂⠃⠾");
}

#[test]
fn fractions_15() -> Result<()> {
    // \frac{\pi}{6}
    return test_japanese_braille(r#"<math><mfrac><mi>π</mi><mn>6</mn></mfrac></math>"#, "⠰⠷⠈⠏⠌⠼⠋⠾");
}

// Square root is dots 345 and other roots are dots 12456 after the index. They apply to one element; anything longer is grouped with dots 236 and 356.
#[test]
fn roots_01() -> Result<()> {
    // \sqrt{5}
    return test_japanese_braille(r#"<math><msqrt><mn>5</mn></msqrt></math>"#, "⠰⠜⠼⠑");
}

#[test]
fn roots_02() -> Result<()> {
    // \sqrt{k}
    return test_japanese_braille(r#"<math><msqrt><mi>k</mi></msqrt></math>"#, "⠰⠜⠅");
}

#[test]
fn roots_03() -> Result<()> {
    // \sqrt{17}
    return test_japanese_braille(r#"<math><msqrt><mn>17</mn></msqrt></math>"#, "⠰⠜⠼⠁⠛");
}

#[test]
fn roots_04() -> Result<()> {
    // \sqrt{6.25}
    return test_japanese_braille(r#"<math><msqrt><mn>6.25</mn></msqrt></math>"#, "⠰⠜⠼⠋⠂⠃⠑");
}

#[test]
fn roots_05() -> Result<()> {
    // \sqrt{pq}
    return test_japanese_braille(r#"<math><msqrt><mrow><mi>p</mi><mi>q</mi></mrow></msqrt></math>"#, "⠰⠜⠦⠏⠟⠴");
}

#[test]
fn roots_06() -> Result<()> {
    // \sqrt{3m}
    return test_japanese_braille(r#"<math><msqrt><mrow><mn>3</mn><mi>m</mi></mrow></msqrt></math>"#, "⠰⠜⠦⠼⠉⠍⠴");
}

#[test]
fn roots_07() -> Result<()> {
    // \sqrt{y-7}
    return test_japanese_braille(r#"<math><msqrt><mrow><mi>y</mi><mo>−</mo><mn>7</mn></mrow></msqrt></math>"#, "⠰⠜⠦⠽⠔⠼⠛⠴");
}

#[test]
fn roots_08() -> Result<()> {
    // \sqrt{-4}
    return test_japanese_braille(r#"<math><msqrt><mrow><mo>−</mo><mn>4</mn></mrow></msqrt></math>"#, "⠰⠜⠦⠔⠼⠙⠴");
}

#[test]
fn roots_09() -> Result<()> {
    // \sqrt{\frac{5}{8}}
    return test_japanese_braille(r#"<math><msqrt><mfrac><mn>5</mn><mn>8</mn></mfrac></msqrt></math>"#, "⠰⠜⠷⠼⠑⠌⠼⠓⠾");
}

#[test]
fn roots_10() -> Result<()> {
    // \sqrt{u^2}
    return test_japanese_braille(r#"<math><msqrt><msup><mi>u</mi><mn>2</mn></msup></msqrt></math>"#, "⠰⠜⠦⠥⠣⠴");
}

#[test]
fn roots_11() -> Result<()> {
    // \sqrt{u_1}
    return test_japanese_braille(r#"<math><msqrt><msub><mi>u</mi><mn>1</mn></msub></msqrt></math>"#, "⠰⠜⠥⠠⠂");
}

#[test]
fn roots_12() -> Result<()> {
    // \sqrt{(r-s)}
    return test_japanese_braille(r#"<math><msqrt><mrow><mo>(</mo><mi>r</mi><mo>−</mo><mi>s</mi><mo>)</mo></mrow></msqrt></math>"#, "⠰⠜⠦⠗⠔⠎⠴");
}

#[test]
fn roots_13() -> Result<()> {
    // \sqrt{(r-s)(r+s)}
    return test_japanese_braille(r#"<math><msqrt><mrow><mo>(</mo><mi>r</mi><mo>−</mo><mi>s</mi><mo>)</mo><mo>(</mo><mi>r</mi><mo>+</mo><mi>s</mi><mo>)</mo></mrow></msqrt></math>"#, "⠰⠜⠦⠦⠗⠔⠎⠴⠦⠗⠢⠎⠴⠴");
}

#[test]
fn roots_14() -> Result<()> {
    // \sqrt{\sqrt{6}}
    return test_japanese_braille(r#"<math><msqrt><msqrt><mn>6</mn></msqrt></msqrt></math>"#, "⠰⠜⠦⠜⠼⠋⠴");
}

#[test]
fn roots_15() -> Result<()> {
    // 4\sqrt{7}
    return test_japanese_braille(r#"<math><mrow><mn>4</mn><msqrt><mn>7</mn></msqrt></mrow></math>"#, "⠼⠙⠜⠼⠛");
}

#[test]
fn roots_16() -> Result<()> {
    // h\sqrt{3}
    return test_japanese_braille(r#"<math><mrow><mi>h</mi><msqrt><mn>3</mn></msqrt></mrow></math>"#, "⠰⠓⠜⠼⠉");
}

#[test]
fn roots_17() -> Result<()> {
    // \sqrt{2}+\sqrt{3}
    return test_japanese_braille(r#"<math><mrow><msqrt><mn>2</mn></msqrt><mo>+</mo><msqrt><mn>3</mn></msqrt></mrow></math>"#, "⠰⠜⠼⠃⠢⠜⠼⠉");
}

#[test]
fn roots_18() -> Result<()> {
    // \frac{\sqrt{3}}{2}
    return test_japanese_braille(r#"<math><mfrac><msqrt><mn>3</mn></msqrt><mn>2</mn></mfrac></math>"#, "⠰⠷⠜⠼⠉⠌⠼⠃⠾");
}

#[test]
fn roots_19() -> Result<()> {
    // \frac{1}{\sqrt{k}}
    return test_japanese_braille(r#"<math><mfrac><mn>1</mn><msqrt><mi>k</mi></msqrt></mfrac></math>"#, "⠰⠷⠼⠁⠌⠜⠅⠾");
}

#[test]
fn roots_20() -> Result<()> {
    // \sqrt[3]{8}
    return test_japanese_braille(r#"<math><mroot><mn>8</mn><mn>3</mn></mroot></math>"#, "⠼⠉⠻⠼⠓");
}

#[test]
fn roots_21() -> Result<()> {
    // \sqrt[4]{t}
    return test_japanese_braille(r#"<math><mroot><mi>t</mi><mn>4</mn></mroot></math>"#, "⠼⠙⠻⠞");
}

#[test]
fn roots_22() -> Result<()> {
    // \sqrt[3]{h+1}
    return test_japanese_braille(r#"<math><mroot><mrow><mi>h</mi><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot></math>"#, "⠼⠉⠻⠦⠓⠢⠼⠁⠴");
}

#[test]
fn roots_23() -> Result<()> {
    // \sqrt[k]{5}
    return test_japanese_braille(r#"<math><mroot><mn>5</mn><mi>k</mi></mroot></math>"#, "⠰⠅⠻⠼⠑");
}

#[test]
fn roots_24() -> Result<()> {
    // \sqrt[2n]{r}
    return test_japanese_braille(r#"<math><mroot><mi>r</mi><mrow><mn>2</mn><mi>n</mi></mrow></mroot></math>"#, "⠰⠦⠼⠃⠝⠴⠻⠗");
}

#[test]
fn roots_25() -> Result<()> {
    // \sqrt[5]{\frac{s}{t}}
    return test_japanese_braille(r#"<math><mroot><mfrac><mi>s</mi><mi>t</mi></mfrac><mn>5</mn></mroot></math>"#, "⠼⠑⠻⠷⠎⠌⠞⠾");
}

#[test]
fn roots_26() -> Result<()> {
    // \sqrt[3]{\sqrt{z}}
    return test_japanese_braille(r#"<math><mroot><msqrt><mi>z</mi></msqrt><mn>3</mn></mroot></math>"#, "⠼⠉⠻⠦⠜⠵⠴");
}

// Exponents 2, 3 and -1 use the short forms dots 126, 146 and 156. Others are dots 45 and one element, grouped if longer.
#[test]
fn superscripts_01() -> Result<()> {
    // y^2
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mn>2</mn></msup></math>"#, "⠰⠽⠣");
}

#[test]
fn superscripts_02() -> Result<()> {
    // y^3
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mn>3</mn></msup></math>"#, "⠰⠽⠩");
}

#[test]
fn superscripts_03() -> Result<()> {
    // y^{-1}
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup></math>"#, "⠰⠽⠱");
}

#[test]
fn superscripts_04() -> Result<()> {
    // 8^2
    return test_japanese_braille(r#"<math><msup><mn>8</mn><mn>2</mn></msup></math>"#, "⠼⠓⠣");
}

#[test]
fn superscripts_05() -> Result<()> {
    // 10^3
    return test_japanese_braille(r#"<math><msup><mn>10</mn><mn>3</mn></msup></math>"#, "⠼⠁⠚⠩");
}

#[test]
fn superscripts_06() -> Result<()> {
    // 7^{-1}
    return test_japanese_braille(r#"<math><msup><mn>7</mn><mrow><mo>−</mo><mn>1</mn></mrow></msup></math>"#, "⠼⠛⠱");
}

#[test]
fn superscripts_07() -> Result<()> {
    // y^5
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mn>5</mn></msup></math>"#, "⠰⠽⠘⠼⠑");
}

#[test]
fn superscripts_08() -> Result<()> {
    // y^{10}
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mn>10</mn></msup></math>"#, "⠰⠽⠘⠼⠁⠚");
}

#[test]
fn superscripts_09() -> Result<()> {
    // y^k
    return test_japanese_braille(r#"<math><msup><mi>y</mi><mi>k</mi></msup></math>"#, "⠰⠽⠘⠅");
}

#[test]
fn superscripts_10() -> Result<()> {
    // 2^n
    return test_japanese_braille(r#"<math><msup><mn>2</mn><mi>n</mi></msup></math>"#, "⠼⠃⠘⠝");
}

#[test]
fn superscripts_11() -> Result<()> {
    // 10^6
    return test_japanese_braille(r#"<math><msup><mn>10</mn><mn>6</mn></msup></math>"#, "⠼⠁⠚⠘⠼⠋");
}

#[test]
fn superscripts_12() -> Result<()> {
    // 10^{-6}
    return test_japanese_braille(r#"<math><msup><mn>10</mn><mrow><mo>−</mo><mn>6</mn></mrow></msup></math>"#, "⠼⠁⠚⠘⠦⠔⠼⠋⠴");
}

#[test]
fn superscripts_13() -> Result<()> {
    // k^{-3}
    return test_japanese_braille(r#"<math><msup><mi>k</mi><mrow><mo>−</mo><mn>3</mn></mrow></msup></math>"#, "⠰⠅⠘⠦⠔⠼⠉⠴");
}

#[test]
fn superscripts_14() -> Result<()> {
    // r^{2m}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><mrow><mn>2</mn><mi>m</mi></mrow></msup></math>"#, "⠰⠗⠘⠦⠼⠃⠍⠴");
}

#[test]
fn superscripts_15() -> Result<()> {
    // r^{m-1}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><mrow><mi>m</mi><mo>−</mo><mn>1</mn></mrow></msup></math>"#, "⠰⠗⠘⠦⠍⠔⠼⠁⠴");
}

#[test]
fn superscripts_16() -> Result<()> {
    // r^{\frac{3}{4}}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><mfrac><mn>3</mn><mn>4</mn></mfrac></msup></math>"#, "⠰⠗⠘⠷⠼⠉⠌⠼⠙⠾");
}

#[test]
fn superscripts_17() -> Result<()> {
    // r^{-\frac{1}{3}}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><mrow><mo>−</mo><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow></msup></math>"#, "⠰⠗⠘⠦⠔⠷⠼⠁⠌⠼⠉⠾⠴");
}

#[test]
fn superscripts_18() -> Result<()> {
    // r^{s^2}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><msup><mi>s</mi><mn>2</mn></msup></msup></math>"#, "⠰⠗⠘⠦⠎⠣⠴");
}

#[test]
fn superscripts_19() -> Result<()> {
    // r^{\sqrt{2}}
    return test_japanese_braille(r#"<math><msup><mi>r</mi><msqrt><mn>2</mn></msqrt></msup></math>"#, "⠰⠗⠘⠦⠜⠼⠃⠴");
}

#[test]
fn superscripts_20() -> Result<()> {
    // 3m^2n
    return test_japanese_braille(r#"<math><mrow><mn>3</mn><msup><mi>m</mi><mn>2</mn></msup><mi>n</mi></mrow></math>"#, "⠼⠉⠍⠣⠝");
}

#[test]
fn superscripts_21() -> Result<()> {
    // 5p^2+6p-7
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><msup><mi>p</mi><mn>2</mn></msup><mo>+</mo><mn>6</mn><mi>p</mi><mo>−</mo><mn>7</mn></mrow></math>"#, "⠼⠑⠏⠣⠢⠼⠋⠏⠔⠼⠛");
}

#[test]
fn superscripts_22() -> Result<()> {
    // p^2q^3
    return test_japanese_braille(r#"<math><mrow><msup><mi>p</mi><mn>2</mn></msup><msup><mi>q</mi><mn>3</mn></msup></mrow></math>"#, "⠰⠏⠣⠟⠩");
}

#[test]
fn superscripts_23() -> Result<()> {
    // h^5a
    return test_japanese_braille(r#"<math><mrow><msup><mi>h</mi><mn>5</mn></msup><mi>a</mi></mrow></math>"#, "⠰⠓⠘⠼⠑⠰⠁");
}

#[test]
fn superscripts_24() -> Result<()> {
    // (p-q)^2
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mi>p</mi><mo>−</mo><mi>q</mi><mo>)</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠦⠏⠔⠟⠴⠣");
}

#[test]
fn superscripts_25() -> Result<()> {
    // (p-q)^3
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mi>p</mi><mo>−</mo><mi>q</mi><mo>)</mo></mrow><mn>3</mn></msup></math>"#, "⠰⠦⠏⠔⠟⠴⠩");
}

#[test]
fn superscripts_26() -> Result<()> {
    // (3k)^{-1}
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mn>3</mn><mi>k</mi><mo>)</mo></mrow><mrow><mo>−</mo><mn>1</mn></mrow></msup></math>"#, "⠰⠦⠼⠉⠅⠴⠱");
}

#[test]
fn superscripts_27() -> Result<()> {
    // (4h)^6
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mn>4</mn><mi>h</mi><mo>)</mo></mrow><mn>6</mn></msup></math>"#, "⠰⠦⠼⠙⠰⠓⠴⠘⠼⠋");
}

#[test]
fn superscripts_28() -> Result<()> {
    // (\frac{p}{q})^2
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mfrac><mi>p</mi><mi>q</mi></mfrac><mo>)</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠦⠷⠏⠌⠟⠾⠴⠣");
}

#[test]
fn superscripts_29() -> Result<()> {
    // \frac{k^2}{4}
    return test_japanese_braille(r#"<math><mfrac><msup><mi>k</mi><mn>2</mn></msup><mn>4</mn></mfrac></math>"#, "⠰⠷⠅⠣⠌⠼⠙⠾");
}

#[test]
fn superscripts_30() -> Result<()> {
    // \pi r^2
    return test_japanese_braille(r#"<math><mrow><mi>π</mi><msup><mi>r</mi><mn>2</mn></msup></mrow></math>"#, "⠰⠈⠏⠗⠣");
}

#[test]
fn superscripts_31() -> Result<()> {
    // R^2
    return test_japanese_braille(r#"<math><msup><mi>R</mi><mn>2</mn></msup></math>"#, "⠰⠠⠗⠣");
}

#[test]
fn superscripts_32() -> Result<()> {
    // 4\times10^8
    return test_japanese_braille(r#"<math><mrow><mn>4</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup></mrow></math>"#, "⠼⠙⠡⠼⠁⠚⠘⠼⠓");
}

// A one-digit subscript is dot 6 and a lowered digit. Others are dots 56 and one element, grouped if longer. After a number, a-j takes dots 56 twice.
#[test]
fn subscripts_01() -> Result<()> {
    // p_1
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mn>1</mn></msub></math>"#, "⠰⠏⠠⠂");
}

#[test]
fn subscripts_02() -> Result<()> {
    // p_8
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mn>8</mn></msub></math>"#, "⠰⠏⠠⠦");
}

#[test]
fn subscripts_03() -> Result<()> {
    // p_0
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mn>0</mn></msub></math>"#, "⠰⠏⠠⠴");
}

#[test]
fn subscripts_04() -> Result<()> {
    // p_9
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mn>9</mn></msub></math>"#, "⠰⠏⠠⠔");
}

#[test]
fn subscripts_05() -> Result<()> {
    // T_3
    return test_japanese_braille(r#"<math><msub><mi>T</mi><mn>3</mn></msub></math>"#, "⠰⠠⠞⠠⠒");
}

#[test]
fn subscripts_06() -> Result<()> {
    // p_{14}
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mn>14</mn></msub></math>"#, "⠰⠏⠰⠼⠁⠙");
}

#[test]
fn subscripts_07() -> Result<()> {
    // p_k
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mi>k</mi></msub></math>"#, "⠰⠏⠰⠅");
}

#[test]
fn subscripts_08() -> Result<()> {
    // p_{k+1}
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mrow><mi>k</mi><mo>+</mo><mn>1</mn></mrow></msub></math>"#, "⠰⠏⠰⠦⠅⠢⠼⠁⠴");
}

#[test]
fn subscripts_09() -> Result<()> {
    // p_{2k}
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mrow><mn>2</mn><mi>k</mi></mrow></msub></math>"#, "⠰⠏⠰⠦⠼⠃⠅⠴");
}

#[test]
fn subscripts_10() -> Result<()> {
    // p_{ij}
    return test_japanese_braille(r#"<math><msub><mi>p</mi><mrow><mi>i</mi><mi>j</mi></mrow></msub></math>"#, "⠰⠏⠰⠦⠊⠚⠴");
}

#[test]
fn subscripts_11() -> Result<()> {
    // \omega_4
    return test_japanese_braille(r#"<math><msub><mi>ω</mi><mn>4</mn></msub></math>"#, "⠰⠈⠺⠠⠲");
}

#[test]
fn subscripts_12() -> Result<()> {
    // \theta_n
    return test_japanese_braille(r#"<math><msub><mi>θ</mi><mi>n</mi></msub></math>"#, "⠰⠈⠹⠰⠝");
}

#[test]
fn subscripts_13() -> Result<()> {
    // 6_a
    return test_japanese_braille(r#"<math><msub><mn>6</mn><mi>a</mi></msub></math>"#, "⠼⠋⠰⠰⠁");
}

#[test]
fn subscripts_14() -> Result<()> {
    // 6_m
    return test_japanese_braille(r#"<math><msub><mn>6</mn><mi>m</mi></msub></math>"#, "⠼⠋⠰⠍");
}

#[test]
fn subscripts_15() -> Result<()> {
    // 45_8
    return test_japanese_braille(r#"<math><msub><mn>45</mn><mn>8</mn></msub></math>"#, "⠼⠙⠑⠠⠦");
}

#[test]
fn subscripts_16() -> Result<()> {
    // p_1+p_2+p_3
    return test_japanese_braille(r#"<math><mrow><msub><mi>p</mi><mn>1</mn></msub><mo>+</mo><msub><mi>p</mi><mn>2</mn></msub><mo>+</mo><msub><mi>p</mi><mn>3</mn></msub></mrow></math>"#, "⠰⠏⠠⠂⠢⠏⠠⠆⠢⠏⠠⠒");
}

#[test]
fn subscripts_17() -> Result<()> {
    // u_{n+1}-u_n=5
    return test_japanese_braille(r#"<math><mrow><msub><mi>u</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msub><mo>−</mo><msub><mi>u</mi><mi>n</mi></msub><mo>=</mo><mn>5</mn></mrow></math>"#, "⠰⠥⠰⠦⠝⠢⠼⠁⠴⠔⠥⠰⠝⠒⠒⠼⠑");
}

#[test]
fn subscripts_18() -> Result<()> {
    // \frac{p_1}{p_2}
    return test_japanese_braille(r#"<math><mfrac><msub><mi>p</mi><mn>1</mn></msub><msub><mi>p</mi><mn>2</mn></msub></mfrac></math>"#, "⠰⠷⠏⠠⠂⠌⠏⠠⠆⠾");
}

#[test]
fn subscripts_19() -> Result<()> {
    // m_1v_1
    return test_japanese_braille(r#"<math><mrow><msub><mi>m</mi><mn>1</mn></msub><msub><mi>v</mi><mn>1</mn></msub></mrow></math>"#, "⠰⠍⠠⠂⠧⠠⠂");
}

#[test]
fn subscripts_20() -> Result<()> {
    // \sqrt{t_2}
    return test_japanese_braille(r#"<math><msqrt><msub><mi>t</mi><mn>2</mn></msub></msqrt></math>"#, "⠰⠜⠞⠠⠆");
}

#[test]
fn subscripts_21() -> Result<()> {
    // p_{k^2}
    return test_japanese_braille(r#"<math><msub><mi>p</mi><msup><mi>k</mi><mn>2</mn></msup></msub></math>"#, "⠰⠏⠰⠦⠅⠣⠴");
}

#[test]
fn subscripts_22() -> Result<()> {
    // B_{-1}
    return test_japanese_braille(r#"<math><msub><mi>B</mi><mrow><mo>−</mo><mn>1</mn></mrow></msub></math>"#, "⠰⠠⠃⠰⠦⠔⠼⠁⠴");
}

// A prime is dots 36, repeated for each prime.
#[test]
fn primes_01() -> Result<()> {
    // p'
    return test_japanese_braille(r#"<math><msup><mi>p</mi><mo>′</mo></msup></math>"#, "⠰⠏⠤");
}

#[test]
fn primes_02() -> Result<()> {
    // p''
    return test_japanese_braille(r#"<math><msup><mi>p</mi><mo>′′</mo></msup></math>"#, "⠰⠏⠤⠤");
}

#[test]
fn primes_03() -> Result<()> {
    // h'(t)
    return test_japanese_braille(r#"<math><mrow><msup><mi>h</mi><mo>′</mo></msup><mo>(</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠓⠤⠦⠞⠴");
}

#[test]
fn primes_04() -> Result<()> {
    // h''(2)
    return test_japanese_braille(r#"<math><mrow><msup><mi>h</mi><mo>′′</mo></msup><mo>(</mo><mn>2</mn><mo>)</mo></mrow></math>"#, "⠰⠓⠤⠤⠦⠼⠃⠴");
}

#[test]
fn primes_05() -> Result<()> {
    // \lb u(t)-v(t)\rb'
    return test_japanese_braille(r#"<math><msup><mrow><mo>{</mo><mi>u</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>−</mo><mi>v</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>}</mo></mrow><mo>′</mo></msup></math>"#, "⠰⠠⠣⠥⠦⠞⠴⠔⠧⠦⠞⠴⠜⠄⠤");
}

#[test]
fn primes_06() -> Result<()> {
    // P'
    return test_japanese_braille(r#"<math><msup><mi>P</mi><mo>′</mo></msup></math>"#, "⠰⠠⠏⠤");
}

#[test]
fn primes_07() -> Result<()> {
    // r'''
    return test_japanese_braille(r#"<math><msup><mi>r</mi><mo>′′′</mo></msup></math>"#, "⠰⠗⠤⠤⠤");
}

#[test]
fn primes_08() -> Result<()> {
    // k'+m'
    return test_japanese_braille(r#"<math><mrow><msup><mi>k</mi><mo>′</mo></msup><mo>+</mo><msup><mi>m</mi><mo>′</mo></msup></mrow></math>"#, "⠰⠅⠤⠢⠍⠤");
}

// A bar over one element is dots 4, 14 after it, and an arrow is dots 4, 25, 135. Anything longer is grouped. Points under an arrow are one element and take the double capital sign.
#[test]
fn bars_and_vectors_01() -> Result<()> {
    // \bar{p}
    return test_japanese_braille(r#"<math><mover><mi>p</mi><mo>¯</mo></mover></math>"#, "⠰⠏⠈⠉");
}

#[test]
fn bars_and_vectors_02() -> Result<()> {
    // \bar{p+q}
    return test_japanese_braille(r#"<math><mover><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow><mo>¯</mo></mover></math>"#, "⠰⠦⠏⠢⠟⠴⠈⠉");
}

#[test]
fn bars_and_vectors_03() -> Result<()> {
    // \bar{k_3}
    return test_japanese_braille(r#"<math><mover><msub><mi>k</mi><mn>3</mn></msub><mo>¯</mo></mover></math>"#, "⠰⠅⠠⠒⠈⠉");
}

#[test]
fn bars_and_vectors_04() -> Result<()> {
    // \bar{u}-\bar{v}
    return test_japanese_braille(r#"<math><mrow><mover><mi>u</mi><mo>¯</mo></mover><mo>−</mo><mover><mi>v</mi><mo>¯</mo></mover></mrow></math>"#, "⠰⠥⠈⠉⠔⠧⠈⠉");
}

#[test]
fn bars_and_vectors_05() -> Result<()> {
    // \vec{u}
    return test_japanese_braille(r#"<math><mover><mi>u</mi><mo>→</mo></mover></math>"#, "⠰⠥⠈⠒⠕");
}

#[test]
fn bars_and_vectors_06() -> Result<()> {
    // \vec{PQ}
    return test_japanese_braille(r#"<math><mover><mrow><mi>P</mi><mi>Q</mi></mrow><mo>→</mo></mover></math>"#, "⠰⠠⠠⠏⠟⠈⠒⠕");
}

#[test]
fn bars_and_vectors_07() -> Result<()> {
    // 3\vec{v}
    return test_japanese_braille(r#"<math><mrow><mn>3</mn><mover><mi>v</mi><mo>→</mo></mover></mrow></math>"#, "⠼⠉⠧⠈⠒⠕");
}

#[test]
fn bars_and_vectors_08() -> Result<()> {
    // \vec{PQ}-\vec{PR}
    return test_japanese_braille(r#"<math><mrow><mover><mrow><mi>P</mi><mi>Q</mi></mrow><mo>→</mo></mover><mo>−</mo><mover><mrow><mi>P</mi><mi>R</mi></mrow><mo>→</mo></mover></mrow></math>"#, "⠰⠠⠠⠏⠟⠈⠒⠕⠔⠠⠠⠏⠗⠈⠒⠕");
}

#[test]
fn bars_and_vectors_09() -> Result<()> {
    // \vec{u}\cdot\vec{v}=0
    return test_japanese_braille(r#"<math><mrow><mover><mi>u</mi><mo>→</mo></mover><mo>⋅</mo><mover><mi>v</mi><mo>→</mo></mover><mo>=</mo><mn>0</mn></mrow></math>"#, "⠰⠥⠈⠒⠕⠄⠧⠈⠒⠕⠒⠒⠼⠚");
}

#[test]
fn bars_and_vectors_10() -> Result<()> {
    // \vec{u'}
    return test_japanese_braille(r#"<math><mover><msup><mi>u</mi><mo>′</mo></msup><mo>→</mo></mover></math>"#, "⠰⠥⠤⠈⠒⠕");
}

// Absolute value bars are dots 1256 on both sides, and the whole is one element.
#[test]
fn absolute_value_01() -> Result<()> {
    // \abs{t}
    return test_japanese_braille(r#"<math><mrow><mo>|</mo><mi>t</mi><mo>|</mo></mrow></math>"#, "⠰⠳⠞⠳");
}

#[test]
fn absolute_value_02() -> Result<()> {
    // \abs{-8}
    return test_japanese_braille(r#"<math><mrow><mo>|</mo><mrow><mo>−</mo><mn>8</mn></mrow><mo>|</mo></mrow></math>"#, "⠰⠳⠔⠼⠓⠳");
}

#[test]
fn absolute_value_03() -> Result<()> {
    // \abs{p-q}
    return test_japanese_braille(r#"<math><mrow><mo>|</mo><mrow><mi>p</mi><mo>−</mo><mi>q</mi></mrow><mo>|</mo></mrow></math>"#, "⠰⠳⠏⠔⠟⠳");
}

#[test]
fn absolute_value_04() -> Result<()> {
    // \abs{p}^2
    return test_japanese_braille(r#"<math><msup><mrow><mo>|</mo><mi>p</mi><mo>|</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠳⠏⠳⠣");
}

#[test]
fn absolute_value_05() -> Result<()> {
    // \sqrt{\abs{t}}
    return test_japanese_braille(r#"<math><msqrt><mrow><mo>|</mo><mi>t</mi><mo>|</mo></mrow></msqrt></math>"#, "⠰⠜⠳⠞⠳");
}

#[test]
fn absolute_value_06() -> Result<()> {
    // \abs{\vec{u}}
    return test_japanese_braille(r#"<math><mrow><mo>|</mo><mover><mi>u</mi><mo>→</mo></mover><mo>|</mo></mrow></math>"#, "⠰⠳⠥⠈⠒⠕⠳");
}

// Factorial is dots 56, 235. In permutations, combinations and binomial coefficients the two numbers are separated by a space.
#[test]
fn counting_01() -> Result<()> {
    // n!
    return test_japanese_braille(r#"<math><mrow><mi>n</mi><mo>!</mo></mrow></math>"#, "⠰⠝⠰⠖");
}

#[test]
fn counting_02() -> Result<()> {
    // 6!
    return test_japanese_braille(r#"<math><mrow><mn>6</mn><mo>!</mo></mrow></math>"#, "⠼⠋⠰⠖");
}

#[test]
fn counting_03() -> Result<()> {
    // (k+1)!
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>k</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>!</mo></mrow></math>"#, "⠰⠦⠅⠢⠼⠁⠴⠰⠖");
}

#[test]
fn counting_04() -> Result<()> {
    // \perm{P}{7}{3}
    return test_japanese_braille(r#"<math><mmultiscripts><mi>P</mi><mn>3</mn><mrow></mrow><mprescripts></mprescripts><mn>7</mn><mrow></mrow></mmultiscripts></math>"#, "⠰⠠⠏⠦⠼⠛⠀⠼⠉⠴");
}

#[test]
fn counting_05() -> Result<()> {
    // \perm{C}{9}{4}
    return test_japanese_braille(r#"<math><mmultiscripts><mi>C</mi><mn>4</mn><mrow></mrow><mprescripts></mprescripts><mn>9</mn><mrow></mrow></mmultiscripts></math>"#, "⠰⠠⠉⠦⠼⠊⠀⠼⠙⠴");
}

#[test]
fn counting_06() -> Result<()> {
    // \perm{H}{5}{2}
    return test_japanese_braille(r#"<math><mmultiscripts><mi>H</mi><mn>2</mn><mrow></mrow><mprescripts></mprescripts><mn>5</mn><mrow></mrow></mmultiscripts></math>"#, "⠰⠠⠓⠦⠼⠑⠀⠼⠃⠴");
}

#[test]
fn counting_07() -> Result<()> {
    // \binom{8}{3}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mfrac linethickness="0"><mn>8</mn><mn>3</mn></mfrac><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠓⠀⠼⠉⠴");
}

#[test]
fn counting_08() -> Result<()> {
    // \binom{m}{k}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mfrac linethickness="0"><mi>m</mi><mi>k</mi></mfrac><mo>)</mo></mrow></math>"#, "⠰⠦⠍⠀⠅⠴");
}

#[test]
fn counting_09() -> Result<()> {
    // \binom{k+1}{2}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mfrac linethickness="0"><mrow><mi>k</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac><mo>)</mo></mrow></math>"#, "⠰⠦⠅⠢⠼⠁⠀⠼⠃⠴");
}

#[test]
fn counting_10() -> Result<()> {
    // \frac{8!}{3!5!}
    return test_japanese_braille(r#"<math><mfrac><mrow><mn>8</mn><mo>!</mo></mrow><mrow><mn>3</mn><mo>!</mo><mn>5</mn><mo>!</mo></mrow></mfrac></math>"#, "⠰⠷⠼⠓⠰⠖⠌⠼⠉⠰⠖⠼⠑⠰⠖⠾");
}

// Under lim the arrow becomes a space, and a space ends the condition, so no grouping is needed.
#[test]
fn limits_01() -> Result<()> {
    // \lim_{t\to2}g(t)
    return test_japanese_braille(r#"<math><mrow><munder><mi>lim</mi><mrow><mi>t</mi><mo>→</mo><mn>2</mn></mrow></munder><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠇⠊⠍⠰⠞⠀⠼⠃⠀⠛⠦⠞⠴");
}

#[test]
fn limits_02() -> Result<()> {
    // \lim_{n\to\infty}p_n
    return test_japanese_braille(r#"<math><mrow><munder><mi>lim</mi><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder><msub><mi>p</mi><mi>n</mi></msub></mrow></math>"#, "⠰⠇⠊⠍⠰⠝⠀⠿⠀⠏⠰⠝");
}

#[test]
fn limits_03() -> Result<()> {
    // \lim_{k\to0}\frac{k}{k+1}=0
    return test_japanese_braille(r#"<math><mrow><munder><mi>lim</mi><mrow><mi>k</mi><mo>→</mo><mn>0</mn></mrow></munder><mfrac><mi>k</mi><mrow><mi>k</mi><mo>+</mo><mn>1</mn></mrow></mfrac><mo>=</mo><mn>0</mn></mrow></math>"#, "⠰⠇⠊⠍⠰⠅⠀⠼⠚⠀⠷⠅⠌⠅⠢⠼⠁⠾⠒⠒⠼⠚");
}

#[test]
fn limits_04() -> Result<()> {
    // \lim_{t\to-\infty}t^3
    return test_japanese_braille(r#"<math><mrow><munder><mi>lim</mi><mrow><mi>t</mi><mo>→</mo><mo>−</mo><mo>∞</mo></mrow></munder><msup><mi>t</mi><mn>3</mn></msup></mrow></math>"#, "⠰⠇⠊⠍⠰⠞⠀⠔⠿⠀⠞⠩");
}

#[test]
fn limits_05() -> Result<()> {
    // \lim_{y\to c}y^2=c^2
    return test_japanese_braille(r#"<math><mrow><munder><mi>lim</mi><mrow><mi>y</mi><mo>→</mo><mi>c</mi></mrow></munder><msup><mi>y</mi><mn>2</mn></msup><mo>=</mo><msup><mi>c</mi><mn>2</mn></msup></mrow></math>"#, "⠰⠇⠊⠍⠰⠽⠀⠉⠀⠽⠣⠒⠒⠉⠣");
}

// The order is the lower script, then primes, then the upper script.
#[test]
fn lower_and_upper_scripts_01() -> Result<()> {
    // p_1^2
    return test_japanese_braille(r#"<math><msubsup><mi>p</mi><mn>1</mn><mn>2</mn></msubsup></math>"#, "⠰⠏⠠⠂⠣");
}

#[test]
fn lower_and_upper_scripts_02() -> Result<()> {
    // p_k^3
    return test_japanese_braille(r#"<math><msubsup><mi>p</mi><mi>k</mi><mn>3</mn></msubsup></math>"#, "⠰⠏⠰⠅⠩");
}

#[test]
fn lower_and_upper_scripts_03() -> Result<()> {
    // u_n^m
    return test_japanese_braille(r#"<math><msubsup><mi>u</mi><mi>n</mi><mi>m</mi></msubsup></math>"#, "⠰⠥⠰⠝⠘⠍");
}

#[test]
fn lower_and_upper_scripts_04() -> Result<()> {
    // p_{k+1}^2
    return test_japanese_braille(r#"<math><msubsup><mi>p</mi><mrow><mi>k</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></msubsup></math>"#, "⠰⠏⠰⠦⠅⠢⠼⠁⠴⠣");
}

#[test]
fn lower_and_upper_scripts_05() -> Result<()> {
    // r_{12}^5
    return test_japanese_braille(r#"<math><msubsup><mi>r</mi><mn>12</mn><mn>5</mn></msubsup></math>"#, "⠰⠗⠰⠼⠁⠃⠘⠼⠑");
}

#[test]
fn lower_and_upper_scripts_06() -> Result<()> {
    // T_0^{-1}
    return test_japanese_braille(r#"<math><msubsup><mi>T</mi><mn>0</mn><mrow><mo>−</mo><mn>1</mn></mrow></msubsup></math>"#, "⠰⠠⠞⠠⠴⠱");
}

#[test]
fn lower_and_upper_scripts_07() -> Result<()> {
    // v'_2
    return test_japanese_braille(r#"<math><msubsup><mi>v</mi><mn>2</mn><mo>′</mo></msubsup></math>"#, "⠰⠧⠠⠆⠤");
}

#[test]
fn lower_and_upper_scripts_08() -> Result<()> {
    // v'_k(t)
    return test_japanese_braille(r#"<math><mrow><msubsup><mi>v</mi><mi>k</mi><mo>′</mo></msubsup><mo>(</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠧⠰⠅⠤⠦⠞⠴");
}

#[test]
fn lower_and_upper_scripts_09() -> Result<()> {
    // B'^2
    return test_japanese_braille(r#"<math><msup><msup><mi>B</mi><mo>′</mo></msup><mn>2</mn></msup></math>"#, "⠰⠠⠃⠤⠣");
}

#[test]
fn lower_and_upper_scripts_10() -> Result<()> {
    // p_1^2+p_2^2
    return test_japanese_braille(r#"<math><mrow><msubsup><mi>p</mi><mn>1</mn><mn>2</mn></msubsup><mo>+</mo><msubsup><mi>p</mi><mn>2</mn><mn>2</mn></msubsup></mrow></math>"#, "⠰⠏⠠⠂⠣⠢⠏⠠⠆⠣");
}

#[test]
fn lower_and_upper_scripts_11() -> Result<()> {
    // (u_1v_1)^2
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><msub><mi>u</mi><mn>1</mn></msub><msub><mi>v</mi><mn>1</mn></msub><mo>)</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠦⠥⠠⠂⠧⠠⠂⠴⠣");
}

#[test]
fn lower_and_upper_scripts_12() -> Result<()> {
    // \sqrt{p_1^2+p_2^2}
    return test_japanese_braille(r#"<math><msqrt><mrow><msubsup><mi>p</mi><mn>1</mn><mn>2</mn></msubsup><mo>+</mo><msubsup><mi>p</mi><mn>2</mn><mn>2</mn></msubsup></mrow></msqrt></math>"#, "⠰⠜⠦⠏⠠⠂⠣⠢⠏⠠⠆⠣⠴");
}

// Under the sum sign the equals sign is one cell. Spaces separate the lower limit, the upper limit and the expression.
#[test]
fn sums_01() -> Result<()> {
    // \sum_{j=1}^{m}j
    return test_japanese_braille(r#"<math><mrow><munderover><mo>∑</mo><mrow><mi>j</mi><mo>=</mo><mn>1</mn></mrow><mi>m</mi></munderover><mi>j</mi></mrow></math>"#, "⠰⠨⠎⠰⠚⠒⠼⠁⠀⠍⠀⠚");
}

#[test]
fn sums_02() -> Result<()> {
    // \sum_{j=0}^{9}2^j
    return test_japanese_braille(r#"<math><mrow><munderover><mo>∑</mo><mrow><mi>j</mi><mo>=</mo><mn>0</mn></mrow><mn>9</mn></munderover><msup><mn>2</mn><mi>j</mi></msup></mrow></math>"#, "⠰⠨⠎⠰⠚⠒⠼⠚⠀⠼⠊⠀⠼⠃⠘⠚");
}

#[test]
fn sums_03() -> Result<()> {
    // \sum_{j=1}^{m-1}j^3
    return test_japanese_braille(r#"<math><mrow><munderover><mo>∑</mo><mrow><mi>j</mi><mo>=</mo><mn>1</mn></mrow><mrow><mi>m</mi><mo>−</mo><mn>1</mn></mrow></munderover><msup><mi>j</mi><mn>3</mn></msup></mrow></math>"#, "⠰⠨⠎⠰⠚⠒⠼⠁⠀⠍⠔⠼⠁⠀⠚⠩");
}

#[test]
fn sums_04() -> Result<()> {
    // \sum_{j=m}^{3m}p_j
    return test_japanese_braille(r#"<math><mrow><munderover><mo>∑</mo><mrow><mi>j</mi><mo>=</mo><mi>m</mi></mrow><mrow><mn>3</mn><mi>m</mi></mrow></munderover><msub><mi>p</mi><mi>j</mi></msub></mrow></math>"#, "⠰⠨⠎⠰⠚⠒⠍⠀⠼⠉⠍⠀⠏⠰⠚");
}

#[test]
fn sums_05() -> Result<()> {
    // \sum_{n=1}^{\infty}\frac{1}{n^2}
    return test_japanese_braille(r#"<math><mrow><munderover><mo>∑</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mo>∞</mo></munderover><mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac></mrow></math>"#, "⠰⠨⠎⠰⠝⠒⠼⠁⠀⠿⠀⠷⠼⠁⠌⠝⠣⠾");
}

#[test]
fn sums_06() -> Result<()> {
    // 3\sum_{j=1}^{m}p_j^2
    return test_japanese_braille(r#"<math><mrow><mn>3</mn><munderover><mo>∑</mo><mrow><mi>j</mi><mo>=</mo><mn>1</mn></mrow><mi>m</mi></munderover><msubsup><mi>p</mi><mi>j</mi><mn>2</mn></msubsup></mrow></math>"#, "⠼⠉⠨⠎⠰⠚⠒⠼⠁⠀⠍⠀⠏⠰⠚⠣");
}

// Limits are written in the same way, never with lowered digits. An integral sign without limits takes no space.
#[test]
fn integrals_01() -> Result<()> {
    // \int g(t)dt
    return test_japanese_braille(r#"<math><mrow><mo>∫</mo><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo><mi>d</mi><mi>t</mi></mrow></math>"#, "⠰⠮⠛⠦⠞⠴⠙⠞");
}

#[test]
fn integrals_02() -> Result<()> {
    // \int5y^4dy=y^5+C
    return test_japanese_braille(r#"<math><mrow><mo>∫</mo><mn>5</mn><msup><mi>y</mi><mn>4</mn></msup><mi>d</mi><mi>y</mi><mo>=</mo><msup><mi>y</mi><mn>5</mn></msup><mo>+</mo><mi>C</mi></mrow></math>"#, "⠰⠮⠼⠑⠽⠘⠼⠙⠰⠙⠽⠒⠒⠽⠘⠼⠑⠢⠠⠉");
}

#[test]
fn integrals_03() -> Result<()> {
    // \int_2^6ydy
    return test_japanese_braille(r#"<math><mrow><msubsup><mo>∫</mo><mn>2</mn><mn>6</mn></msubsup><mi>y</mi><mi>d</mi><mi>y</mi></mrow></math>"#, "⠰⠮⠰⠼⠃⠀⠼⠋⠀⠽⠙⠽");
}

#[test]
fn integrals_04() -> Result<()> {
    // \int_0^{\pi}g(t)dt
    return test_japanese_braille(r#"<math><mrow><msubsup><mo>∫</mo><mn>0</mn><mi>π</mi></msubsup><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo><mi>d</mi><mi>t</mi></mrow></math>"#, "⠰⠮⠰⠼⠚⠀⠈⠏⠀⠛⠦⠞⠴⠙⠞");
}

#[test]
fn integrals_05() -> Result<()> {
    // \int_{-c}^{c}y^3dy=0
    return test_japanese_braille(r#"<math><mrow><msubsup><mo>∫</mo><mrow><mo>−</mo><mi>c</mi></mrow><mi>c</mi></msubsup><msup><mi>y</mi><mn>3</mn></msup><mi>d</mi><mi>y</mi><mo>=</mo><mn>0</mn></mrow></math>"#, "⠰⠮⠰⠔⠉⠀⠉⠀⠽⠩⠙⠽⠒⠒⠼⠚");
}

#[test]
fn integrals_06() -> Result<()> {
    // \int_0^{\infty}h(t)dt
    return test_japanese_braille(r#"<math><mrow><msubsup><mo>∫</mo><mn>0</mn><mo>∞</mo></msubsup><mi>h</mi><mo>(</mo><mi>t</mi><mo>)</mo><mi>d</mi><mi>t</mi></mrow></math>"#, "⠰⠮⠰⠼⠚⠀⠿⠀⠓⠦⠞⠴⠙⠞");
}

#[test]
fn integrals_07() -> Result<()> {
    // [y^2]_1^3=8
    return test_japanese_braille(r#"<math><mrow><msubsup><mrow><mo>[</mo><msup><mi>y</mi><mn>2</mn></msup><mo>]</mo></mrow><mn>1</mn><mn>3</mn></msubsup><mo>=</mo><mn>8</mn></mrow></math>"#, "⠰⠠⠷⠽⠣⠾⠄⠰⠼⠁⠀⠼⠉⠀⠒⠒⠼⠓");
}

#[test]
fn integrals_08() -> Result<()> {
    // \int_p^qg(t)dt=G(q)-G(p)
    return test_japanese_braille(r#"<math><mrow><msubsup><mo>∫</mo><mi>p</mi><mi>q</mi></msubsup><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo><mi>d</mi><mi>t</mi><mo>=</mo><mi>G</mi><mo>(</mo><mi>q</mi><mo>)</mo><mo>−</mo><mi>G</mi><mo>(</mo><mi>p</mi><mo>)</mo></mrow></math>"#, "⠰⠮⠰⠏⠀⠟⠀⠛⠦⠞⠴⠙⠞⠒⠒⠠⠛⠦⠟⠴⠔⠠⠛⠦⠏⠴");
}

#[test]
fn integrals_09() -> Result<()> {
    // \frac{1}{2}\int_0^4y^2dy
    return test_japanese_braille(r#"<math><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><msubsup><mo>∫</mo><mn>0</mn><mn>4</mn></msubsup><msup><mi>y</mi><mn>2</mn></msup><mi>d</mi><mi>y</mi></mrow></math>"#, "⠰⠷⠼⠁⠌⠼⠃⠾⠮⠰⠼⠚⠀⠼⠙⠀⠽⠣⠙⠽");
}

// Several structures together.
#[test]
fn combined_01() -> Result<()> {
    // y=\frac{3}{4}x^2-6
    return test_japanese_braille(r#"<math><mrow><mi>y</mi><mo>=</mo><mfrac><mn>3</mn><mn>4</mn></mfrac><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>6</mn></mrow></math>"#, "⠰⠽⠒⠒⠷⠼⠉⠌⠼⠙⠾⠭⠣⠔⠼⠋");
}

#[test]
fn combined_02() -> Result<()> {
    // \frac{r^2-1}{r-1}=r+1
    return test_japanese_braille(r#"<math><mrow><mfrac><mrow><msup><mi>r</mi><mn>2</mn></msup><mo>−</mo><mn>1</mn></mrow><mrow><mi>r</mi><mo>−</mo><mn>1</mn></mrow></mfrac><mo>=</mo><mi>r</mi><mo>+</mo><mn>1</mn></mrow></math>"#, "⠰⠷⠗⠣⠔⠼⠁⠌⠗⠔⠼⠁⠾⠒⠒⠗⠢⠼⠁");
}

#[test]
fn combined_03() -> Result<()> {
    // m=\frac{y_2-y_1}{x_2-x_1}
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>=</mo><mfrac><mrow><msub><mi>y</mi><mn>2</mn></msub><mo>−</mo><msub><mi>y</mi><mn>1</mn></msub></mrow><mrow><msub><mi>x</mi><mn>2</mn></msub><mo>−</mo><msub><mi>x</mi><mn>1</mn></msub></mrow></mfrac></mrow></math>"#, "⠰⠍⠒⠒⠷⠽⠠⠆⠔⠽⠠⠂⠌⠭⠠⠆⠔⠭⠠⠂⠾");
}

#[test]
fn combined_04() -> Result<()> {
    // V=\frac{4}{3}\pi r^3
    return test_japanese_braille(r#"<math><mrow><mi>V</mi><mo>=</mo><mfrac><mn>4</mn><mn>3</mn></mfrac><mi>π</mi><msup><mi>r</mi><mn>3</mn></msup></mrow></math>"#, "⠰⠠⠧⠒⠒⠷⠼⠙⠌⠼⠉⠾⠈⠏⠗⠩");
}

#[test]
fn combined_05() -> Result<()> {
    // h=\sqrt{p^2+q^2}
    return test_japanese_braille(r#"<math><mrow><mi>h</mi><mo>=</mo><msqrt><mrow><msup><mi>p</mi><mn>2</mn></msup><mo>+</mo><msup><mi>q</mi><mn>2</mn></msup></mrow></msqrt></mrow></math>"#, "⠰⠓⠒⠒⠜⠦⠏⠣⠢⠟⠣⠴");
}

#[test]
fn combined_06() -> Result<()> {
    // S=\frac{k(k+1)}{2}
    return test_japanese_braille(r#"<math><mrow><mi>S</mi><mo>=</mo><mfrac><mrow><mi>k</mi><mo>(</mo><mi>k</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></mfrac></mrow></math>"#, "⠰⠠⠎⠒⠒⠷⠅⠦⠅⠢⠼⠁⠴⠌⠼⠃⠾");
}

#[test]
fn combined_07() -> Result<()> {
    // (p+q)^2=p^2+2pq+q^2
    return test_japanese_braille(r#"<math><mrow><msup><mrow><mo>(</mo><mi>p</mi><mo>+</mo><mi>q</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>=</mo><msup><mi>p</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mi>p</mi><mi>q</mi><mo>+</mo><msup><mi>q</mi><mn>2</mn></msup></mrow></math>"#, "⠰⠦⠏⠢⠟⠴⠣⠒⠒⠏⠣⠢⠼⠃⠏⠟⠢⠟⠣");
}

#[test]
fn combined_08() -> Result<()> {
    // \frac{1}{\sqrt{5}-2}=\sqrt{5}+2
    return test_japanese_braille(r#"<math><mrow><mfrac><mn>1</mn><mrow><msqrt><mn>5</mn></msqrt><mo>−</mo><mn>2</mn></mrow></mfrac><mo>=</mo><msqrt><mn>5</mn></msqrt><mo>+</mo><mn>2</mn></mrow></math>"#, "⠰⠷⠼⠁⠌⠜⠼⠑⠔⠼⠃⠾⠒⠒⠜⠼⠑⠢⠼⠃");
}

// Union and intersection have a space on both sides. The other set symbols have no spaces, and dot 46 negates them.
#[test]
fn relations_and_sets_01() -> Result<()> {
    // P\cup Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>∪</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠀⠬⠀⠠⠟");
}

#[test]
fn relations_and_sets_02() -> Result<()> {
    // P\cap Q=Q\cap P
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>∩</mo><mi>Q</mi><mo>=</mo><mi>Q</mi><mo>∩</mo><mi>P</mi></mrow></math>"#, "⠰⠠⠏⠀⠩⠀⠠⠟⠒⠒⠠⠟⠀⠩⠀⠠⠏");
}

#[test]
fn relations_and_sets_03() -> Result<()> {
    // 5\in P
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><mo>∈</mo><mi>P</mi></mrow></math>"#, "⠼⠑⠖⠠⠏");
}

#[test]
fn relations_and_sets_04() -> Result<()> {
    // P\ni k
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>∋</mo><mi>k</mi></mrow></math>"#, "⠰⠠⠏⠲⠅");
}

#[test]
fn relations_and_sets_05() -> Result<()> {
    // t\notin P
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>∉</mo><mi>P</mi></mrow></math>"#, "⠰⠞⠨⠖⠠⠏");
}

#[test]
fn relations_and_sets_06() -> Result<()> {
    // P\subset Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊂</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠖⠂⠠⠟");
}

#[test]
fn relations_and_sets_07() -> Result<()> {
    // P\supset Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊃</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠐⠲⠠⠟");
}

#[test]
fn relations_and_sets_08() -> Result<()> {
    // P\subseteq Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊆</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠖⠒⠠⠟");
}

#[test]
fn relations_and_sets_09() -> Result<()> {
    // P\supseteq Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊇</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠒⠲⠠⠟");
}

#[test]
fn relations_and_sets_10() -> Result<()> {
    // P\nsubset Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊄</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠨⠖⠂⠠⠟");
}

#[test]
fn relations_and_sets_11() -> Result<()> {
    // P\nsupset Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊅</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠨⠐⠲⠠⠟");
}

#[test]
fn relations_and_sets_12() -> Result<()> {
    // P\subsetneq Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊊</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠖⠂⠨⠒⠠⠟");
}

#[test]
fn relations_and_sets_13() -> Result<()> {
    // P\supsetneq Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊋</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠐⠲⠨⠒⠠⠟");
}

#[test]
fn relations_and_sets_14() -> Result<()> {
    // P=\emptyset
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>=</mo><mo>∅</mo></mrow></math>"#, "⠰⠠⠏⠒⠒⠨⠼⠚");
}

#[test]
fn relations_and_sets_15() -> Result<()> {
    // (P\cup Q)\cap T
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>P</mi><mo>∪</mo><mi>Q</mi><mo>)</mo><mo>∩</mo><mi>T</mi></mrow></math>"#, "⠰⠦⠠⠏⠀⠬⠀⠠⠟⠴⠀⠩⠀⠠⠞");
}

#[test]
fn relations_and_sets_16() -> Result<()> {
    // \bar{P\cup Q}=\bar{P}\cap\bar{Q}
    return test_japanese_braille(r#"<math><mrow><mover><mrow><mi>P</mi><mo>∪</mo><mi>Q</mi></mrow><mo>¯</mo></mover><mo>=</mo><mover><mi>P</mi><mo>¯</mo></mover><mo>∩</mo><mover><mi>Q</mi><mo>¯</mo></mover></mrow></math>"#, "⠰⠦⠠⠏⠀⠬⠀⠠⠟⠴⠈⠉⠒⠒⠠⠏⠈⠉⠀⠩⠀⠠⠟⠈⠉");
}

// The vertical line in a set is dots 456 and a space. Absolute value bars are different.
#[test]
fn set_builder_01() -> Result<()> {
    // T=\lb t\mid t>4\rb
    return test_japanese_braille(r#"<math><mrow><mi>T</mi><mo>=</mo><mo>{</mo><mi>t</mi><mo>|</mo><mi>t</mi><mo>&gt;</mo><mn>4</mn><mo>}</mo></mrow></math>"#, "⠰⠠⠞⠒⠒⠠⠣⠞⠸⠀⠞⠢⠢⠼⠙⠜⠄");
}

#[test]
fn set_builder_02() -> Result<()> {
    // \lb k\mid 0<k\le9\rb
    return test_japanese_braille(r#"<math><mrow><mo>{</mo><mi>k</mi><mo>|</mo><mn>0</mn><mo>&lt;</mo><mi>k</mi><mo>≦</mo><mn>9</mn><mo>}</mo></mrow></math>"#, "⠰⠠⠣⠅⠸⠀⠼⠚⠔⠔⠅⠖⠖⠼⠊⠜⠄");
}

#[test]
fn set_builder_03() -> Result<()> {
    // \lb(m,n)\mid m+n=6\rb
    return test_japanese_braille(r#"<math><mrow><mo>{</mo><mo>(</mo><mi>m</mi><mo>,</mo><mi>n</mi><mo>)</mo><mo>|</mo><mi>m</mi><mo>+</mo><mi>n</mi><mo>=</mo><mn>6</mn><mo>}</mo></mrow></math>"#, "⠰⠠⠣⠦⠍⠂⠀⠝⠴⠸⠀⠍⠢⠝⠒⠒⠼⠋⠜⠄");
}

#[test]
fn set_builder_04() -> Result<()> {
    // \lb t\mid\abs{t}<2\rb
    return test_japanese_braille(r#"<math><mrow><mo>{</mo><mi>t</mi><mo>|</mo><mrow><mo>|</mo><mi>t</mi><mo>|</mo></mrow><mo>&lt;</mo><mn>2</mn><mo>}</mo></mrow></math>"#, "⠰⠠⠣⠞⠸⠀⠳⠞⠳⠔⠔⠼⠃⠜⠄");
}

// Symbols for figures.
#[test]
fn geometry_01() -> Result<()> {
    // \angle P=60\deg
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>P</mi><mo>=</mo><msup><mn>60</mn><mo>°</mo></msup></mrow></math>"#, "⠰⠹⠠⠏⠒⠒⠼⠋⠚⠰⠙");
}

#[test]
fn geometry_02() -> Result<()> {
    // \angle P=\angle Q
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>P</mi><mo>=</mo><mo>∠</mo><mi>Q</mi></mrow></math>"#, "⠰⠹⠠⠏⠒⠒⠹⠠⠟");
}

#[test]
fn geometry_03() -> Result<()> {
    // m\parallel n
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>∥</mo><mi>n</mi></mrow></math>"#, "⠰⠍⠰⠆⠝");
}

#[test]
fn geometry_04() -> Result<()> {
    // m\perp n
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>⊥</mo><mi>n</mi></mrow></math>"#, "⠰⠍⠴⠄⠝");
}

#[test]
fn geometry_05() -> Result<()> {
    // \triangle P\equiv\triangle Q
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><mi>P</mi><mo>≡</mo><mo>△</mo><mi>Q</mi></mrow></math>"#, "⠰⠬⠠⠏⠶⠶⠬⠠⠟");
}

#[test]
fn geometry_06() -> Result<()> {
    // \triangle P\sim\triangle Q
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><mi>P</mi><mo>∽</mo><mo>△</mo><mi>Q</mi></mrow></math>"#, "⠰⠬⠠⠏⠠⠄⠬⠠⠟");
}

// Arrows on the line have a space on both sides.
#[test]
fn arrows_01() -> Result<()> {
    // p\to q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>→</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠀⠒⠕⠀⠟");
}

#[test]
fn arrows_02() -> Result<()> {
    // p\From q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>←</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠀⠪⠒⠀⠟");
}

#[test]
fn arrows_03() -> Result<()> {
    // p\Both q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>↔</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠀⠪⠒⠕⠀⠟");
}

#[test]
fn arrows_04() -> Result<()> {
    // u\Implies v
    return test_japanese_braille(r#"<math><mrow><mi>u</mi><mo>⇒</mo><mi>v</mi></mrow></math>"#, "⠰⠥⠀⠒⠒⠕⠀⠧");
}

#[test]
fn arrows_05() -> Result<()> {
    // u\If v
    return test_japanese_braille(r#"<math><mrow><mi>u</mi><mo>⇐</mo><mi>v</mi></mrow></math>"#, "⠰⠥⠀⠪⠒⠒⠀⠧");
}

#[test]
fn arrows_06() -> Result<()> {
    // u\Iff v
    return test_japanese_braille(r#"<math><mrow><mi>u</mi><mo>⇔</mo><mi>v</mi></mrow></math>"#, "⠰⠥⠀⠪⠒⠒⠕⠀⠧");
}

#[test]
fn arrows_07() -> Result<()> {
    // t=2\Implies t^2=4
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>=</mo><mn>2</mn><mo>⇒</mo><msup><mi>t</mi><mn>2</mn></msup><mo>=</mo><mn>4</mn></mrow></math>"#, "⠰⠞⠒⠒⠼⠃⠀⠒⠒⠕⠀⠞⠣⠒⠒⠼⠙");
}

// Function names are written with letters, and no space follows. A function and its argument count as one element.
#[test]
fn functions_01() -> Result<()> {
    // \sin t
    return test_japanese_braille(r#"<math><mrow><mi>sin</mi><mi>t</mi></mrow></math>"#, "⠰⠎⠊⠝⠞");
}

#[test]
fn functions_02() -> Result<()> {
    // \cos30\deg
    return test_japanese_braille(r#"<math><mrow><mi>cos</mi><msup><mn>30</mn><mo>°</mo></msup></mrow></math>"#, "⠰⠉⠕⠎⠼⠉⠚⠰⠙");
}

#[test]
fn functions_03() -> Result<()> {
    // \tan45\deg=1
    return test_japanese_braille(r#"<math><mrow><mi>tan</mi><msup><mn>45</mn><mo>°</mo></msup><mo>=</mo><mn>1</mn></mrow></math>"#, "⠰⠞⠁⠝⠼⠙⠑⠰⠙⠒⠒⠼⠁");
}

#[test]
fn functions_04() -> Result<()> {
    // \log7
    return test_japanese_braille(r#"<math><mrow><mi>log</mi><mn>7</mn></mrow></math>"#, "⠰⠇⠕⠛⠼⠛");
}

#[test]
fn functions_05() -> Result<()> {
    // \log_25
    return test_japanese_braille(r#"<math><msub><mi>log</mi><mn>25</mn></msub></math>"#, "⠰⠇⠕⠛⠰⠼⠃⠑");
}

#[test]
fn functions_06() -> Result<()> {
    // \log_{12}k
    return test_japanese_braille(r#"<math><mrow><msub><mi>log</mi><mn>12</mn></msub><mi>k</mi></mrow></math>"#, "⠰⠇⠕⠛⠰⠼⠁⠃⠅");
}

#[test]
fn functions_07() -> Result<()> {
    // \sin^2t
    return test_japanese_braille(r#"<math><mrow><msup><mi>sin</mi><mn>2</mn></msup><mi>t</mi></mrow></math>"#, "⠰⠎⠊⠝⠣⠞");
}

#[test]
fn functions_08() -> Result<()> {
    // 2\sin t\cos t
    return test_japanese_braille(r#"<math><mrow><mn>2</mn><mi>sin</mi><mi>t</mi><mi>cos</mi><mi>t</mi></mrow></math>"#, "⠼⠃⠎⠊⠝⠞⠉⠕⠎⠞");
}

#[test]
fn functions_09() -> Result<()> {
    // \log(p+q)
    return test_japanese_braille(r#"<math><mrow><mi>log</mi><mo>(</mo><mi>p</mi><mo>+</mo><mi>q</mi><mo>)</mo></mrow></math>"#, "⠰⠇⠕⠛⠦⠏⠢⠟⠴");
}

#[test]
fn functions_10() -> Result<()> {
    // \exp(-t)
    return test_japanese_braille(r#"<math><mrow><mi>exp</mi><mo>(</mo><mo>−</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠑⠭⠏⠦⠔⠞⠴");
}

#[test]
fn functions_11() -> Result<()> {
    // \frac{\sin t}{t}
    return test_japanese_braille(r#"<math><mfrac><mrow><mi>sin</mi><mi>t</mi></mrow><mi>t</mi></mfrac></math>"#, "⠰⠷⠎⠊⠝⠞⠌⠞⠾");
}

#[test]
fn functions_12() -> Result<()> {
    // 2^{\log t}
    return test_japanese_braille(r#"<math><msup><mn>2</mn><mrow><mi>log</mi><mi>t</mi></mrow></msup></math>"#, "⠼⠃⠘⠇⠕⠛⠞");
}

#[test]
fn functions_13() -> Result<()> {
    // \sqrt{\sin t}
    return test_japanese_braille(r#"<math><msqrt><mrow><mi>sin</mi><mi>t</mi></mrow></msqrt></math>"#, "⠰⠜⠎⠊⠝⠞");
}

#[test]
fn functions_14() -> Result<()> {
    // \sin^{-1}k
    return test_japanese_braille(r#"<math><mrow><msup><mi>sin</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup><mi>k</mi></mrow></math>"#, "⠰⠎⠊⠝⠱⠅");
}

// Matrices are in dots 236 and 356. A space separates elements, and dots 345 between spaces ends every row but the last.
#[test]
fn matrices_01() -> Result<()> {
    // \mat{5;6/7;8}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr><mtr><mtd><mn>7</mn></mtd><mtd><mn>8</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠑⠀⠼⠋⠀⠜⠀⠼⠛⠀⠼⠓⠴");
}

#[test]
fn matrices_02() -> Result<()> {
    // \mat{p;q/r;s}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>p</mi></mtd><mtd><mi>q</mi></mtd></mtr><mtr><mtd><mi>r</mi></mtd><mtd><mi>s</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠏⠀⠟⠀⠜⠀⠗⠀⠎⠴");
}

#[test]
fn matrices_03() -> Result<()> {
    // \mat{3;0;-1/2;6;4}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mn>3</mn></mtd><mtd><mn>0</mn></mtd><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd></mtr><mtr><mtd><mn>2</mn></mtd><mtd><mn>6</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠉⠀⠼⠚⠀⠔⠼⠁⠀⠜⠀⠼⠃⠀⠼⠋⠀⠼⠙⠴");
}

#[test]
fn matrices_04() -> Result<()> {
    // \mat{m/n}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>m</mi></mtd></mtr><mtr><mtd><mi>n</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠍⠀⠜⠀⠝⠴");
}

#[test]
fn matrices_05() -> Result<()> {
    // \mat{\frac{1}{2};0/0;k^2}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mfrac><mn>1</mn><mn>2</mn></mfrac></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><msup><mi>k</mi><mn>2</mn></msup></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠷⠼⠁⠌⠼⠃⠾⠀⠼⠚⠀⠜⠀⠼⠚⠀⠅⠣⠴");
}

#[test]
fn matrices_06() -> Result<()> {
    // 2\mat{5;1/0;7}+\mat{1;1/3;2}
    return test_japanese_braille(r#"<math><mrow><mn>2</mn><mrow><mo>(</mo><mtable><mtr><mtd><mn>5</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>7</mn></mtd></mtr></mtable><mo>)</mo></mrow><mo>+</mo><mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>2</mn></mtd></mtr></mtable><mo>)</mo></mrow></mrow></math>"#, "⠼⠃⠦⠼⠑⠀⠼⠁⠀⠜⠀⠼⠚⠀⠼⠛⠴⠢⠦⠼⠁⠀⠼⠁⠀⠜⠀⠼⠉⠀⠼⠃⠴");
}

#[test]
fn matrices_07() -> Result<()> {
    // \mat{p+q;r/s;t_1}
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow></mtd><mtd><mi>r</mi></mtd></mtr><mtr><mtd><mi>s</mi></mtd><mtd><msub><mi>t</mi><mn>1</mn></msub></mtd></mtr></mtable><mo>)</mo></mrow></math>"#, "⠰⠦⠏⠢⠟⠀⠗⠀⠜⠀⠎⠀⠞⠠⠂⠴");
}

// Left scripts come first. Dot 3 separates them from a letter before them.
#[test]
fn left_scripts_01() -> Result<()> {
    // \trans{t}{B}
    return test_japanese_braille(r#"<math><mmultiscripts><mi>B</mi><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts></math>"#, "⠰⠘⠞⠠⠃");
}

#[test]
fn left_scripts_02() -> Result<()> {
    // B\trans{t}{B}
    return test_japanese_braille(r#"<math><mrow><mi>B</mi><mmultiscripts><mi>B</mi><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts></mrow></math>"#, "⠰⠠⠃⠄⠘⠞⠠⠃");
}

#[test]
fn left_scripts_03() -> Result<()> {
    // C=\trans{t}{B}
    return test_japanese_braille(r#"<math><mrow><mi>C</mi><mo>=</mo><mmultiscripts><mi>B</mi><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts></mrow></math>"#, "⠰⠠⠉⠒⠒⠘⠞⠠⠃");
}

#[test]
fn left_scripts_04() -> Result<()> {
    // \trans{t}{(BC)}=\trans{t}{C}\trans{t}{B}
    return test_japanese_braille(r#"<math><mrow><mmultiscripts><mrow><mo>(</mo><mi>B</mi><mi>C</mi><mo>)</mo></mrow><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts><mo>=</mo><mmultiscripts><mi>C</mi><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts><mmultiscripts><mi>B</mi><mprescripts></mprescripts><mrow></mrow><mi>t</mi></mmultiscripts></mrow></math>"#, "⠰⠘⠞⠦⠠⠃⠠⠉⠴⠒⠒⠘⠞⠠⠉⠄⠘⠞⠠⠃");
}

// Composition, therefore and because.
#[test]
fn other_symbols_01() -> Result<()> {
    // g\circ h
    return test_japanese_braille(r#"<math><mrow><mi>g</mi><mo>∘</mo><mi>h</mi></mrow></math>"#, "⠰⠛⠂⠓");
}

#[test]
fn other_symbols_02() -> Result<()> {
    // (g\circ h)(t)=g(h(t))
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>g</mi><mo>∘</mo><mi>h</mi><mo>)</mo><mo>(</mo><mi>t</mi><mo>)</mo><mo>=</mo><mi>g</mi><mo>(</mo><mi>h</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>)</mo></mrow></math>"#, "⠰⠦⠛⠂⠓⠴⠦⠞⠴⠒⠒⠛⠦⠓⠦⠞⠴⠴");
}

#[test]
fn other_symbols_03() -> Result<()> {
    // \therefore t=5
    return test_japanese_braille(r#"<math><mrow><mo>∴</mo><mi>t</mi><mo>=</mo><mn>5</mn></mrow></math>"#, "⠌⠄⠀⠀⠰⠞⠒⠒⠼⠑");
}

#[test]
fn other_symbols_04() -> Result<()> {
    // \because t>0
    return test_japanese_braille(r#"<math><mrow><mo>∵</mo><mi>t</mi><mo>&gt;</mo><mn>0</mn></mrow></math>"#, "⠡⠁⠀⠀⠰⠞⠢⠢⠼⠚");
}

#[test]
fn other_symbols_05() -> Result<()> {
    // \therefore s=3,t=1
    return test_japanese_braille(r#"<math><mrow><mo>∴</mo><mi>s</mi><mo>=</mo><mn>3</mn><mo>,</mo><mi>t</mi><mo>=</mo><mn>1</mn></mrow></math>"#, "⠌⠄⠀⠀⠰⠎⠒⠒⠼⠉⠀⠰⠞⠒⠒⠼⠁");
}

// A hidden digit or sign is all dots. A blank is dots 456, 1346, 1346, 123, with its label before it.
#[test]
fn hidden_digits_and_blanks_01() -> Result<()> {
    // \num{7□}
    return test_japanese_braille(r#"<math><mn>7□</mn></math>"#, "⠼⠛⠿");
}

#[test]
fn hidden_digits_and_blanks_02() -> Result<()> {
    // \num{4□8}
    return test_japanese_braille(r#"<math><mn>4□8</mn></math>"#, "⠼⠙⠿⠓");
}

#[test]
fn hidden_digits_and_blanks_03() -> Result<()> {
    // \num{□9}+5=64
    return test_japanese_braille(r#"<math><mrow><mn>□9</mn><mo>+</mo><mn>5</mn><mo>=</mo><mn>64</mn></mrow></math>"#, "⠼⠿⠊⠢⠼⠑⠒⠒⠼⠋⠙");
}

#[test]
fn hidden_digits_and_blanks_04() -> Result<()> {
    // 8□6=48
    return test_japanese_braille(r#"<math><mrow><mn>8</mn><mo>□</mo><mn>6</mn><mo>=</mo><mn>48</mn></mrow></math>"#, "⠼⠓⠿⠼⠋⠒⠒⠼⠙⠓");
}

#[test]
fn hidden_digits_and_blanks_05() -> Result<()> {
    // k=\blank
    return test_japanese_braille(r#"<math><mrow><mi>k</mi><mo>=</mo><mo>▭</mo></mrow></math>"#, "⠰⠅⠒⠒⠸⠭⠭⠇");
}

#[test]
fn hidden_digits_and_blanks_06() -> Result<()> {
    // k=(イ)\blank
    return test_japanese_braille(r#"<math><mrow><mi>k</mi><mo>=</mo><mo>(</mo><mi>イ</mi><mo>)</mo><mo>▭</mo></mrow></math>"#, "⠰⠅⠒⠒⠶⠃⠶⠸⠭⠭⠇");
}

#[test]
fn hidden_digits_and_blanks_07() -> Result<()> {
    // (ウ)\blank+4=9
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>ウ</mi><mo>)</mo><mo>▭</mo><mo>+</mo><mn>4</mn><mo>=</mo><mn>9</mn></mrow></math>"#, "⠰⠶⠉⠶⠸⠭⠭⠇⠢⠼⠙⠒⠒⠼⠊");
}

#[test]
fn hidden_digits_and_blanks_08() -> Result<()> {
    // t=(c)\blank
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>=</mo><mo>(</mo><mi>c</mi><mo>)</mo><mo>▭</mo></mrow></math>"#, "⠰⠞⠒⠒⠶⠰⠉⠶⠸⠭⠭⠇");
}

#[test]
fn hidden_digits_and_blanks_09() -> Result<()> {
    // \boxed{カ}=6
    return test_japanese_braille(r#"<math><mrow><menclose notation="box"><mi>カ</mi></menclose><mo>=</mo><mn>6</mn></mrow></math>"#, "⠰⠶⠡⠶⠸⠭⠭⠇⠒⠒⠼⠋");
}

#[test]
fn hidden_digits_and_blanks_10() -> Result<()> {
    // m=(\w{ク_ケ})
    return test_japanese_braille(r#"<math><mrow><mi>m</mi><mo>=</mo><mo>(</mo><mtext>ク ケ</mtext><mo>)</mo></mrow></math>"#, "⠰⠍⠒⠒⠶⠩⠀⠫⠶");
}

#[test]
fn hidden_digits_and_blanks_11() -> Result<()> {
    // \frac{(サ)}{(シ)}
    return test_japanese_braille(r#"<math><mfrac><mrow><mo>(</mo><mi>サ</mi><mo>)</mo></mrow><mrow><mo>(</mo><mi>シ</mi><mo>)</mo></mrow></mfrac></math>"#, "⠰⠷⠶⠱⠶⠌⠶⠳⠶⠾");
}

// Japanese words are in dots 2356. The reading of kanji is not known, so each one is all dots.
#[test]
fn japanese_words_01() -> Result<()> {
    // \w{たて}\times\w{よこ}
    return test_japanese_braille(r#"<math><mrow><mtext>たて</mtext><mo>×</mo><mtext>よこ</mtext></mrow></math>"#, "⠰⠶⠕⠟⠶⠡⠶⠜⠪⠶");
}

#[test]
fn japanese_words_02() -> Result<()> {
    // \w{きょり}\div\w{じかん}
    return test_japanese_braille(r#"<math><mrow><mtext>きょり</mtext><mo>÷</mo><mtext>じかん</mtext></mrow></math>"#, "⠰⠶⠈⠪⠓⠶⠌⠌⠶⠐⠳⠡⠴⠶");
}

#[test]
fn japanese_words_03() -> Result<()> {
    // \w{ガッコウ}
    return test_japanese_braille(r#"<math><mtext>ガッコウ</mtext></math>"#, "⠰⠶⠐⠡⠂⠪⠒⠶");
}

#[test]
fn japanese_words_04() -> Result<()> {
    // \w{ピョンピョン}
    return test_japanese_braille(r#"<math><mtext>ピョンピョン</mtext></math>"#, "⠰⠶⠨⠮⠴⠨⠮⠴⠶");
}

#[test]
fn japanese_words_05() -> Result<()> {
    // \w{ぎゅうにゅう}=3
    return test_japanese_braille(r#"<math><mrow><mtext>ぎゅうにゅう</mtext><mo>=</mo><mn>3</mn></mrow></math>"#, "⠰⠶⠘⠩⠒⠈⠍⠒⠶⠒⠒⠼⠉");
}

#[test]
fn japanese_words_06() -> Result<()> {
    // \w{道のり}=4\times\w{時間}
    return test_japanese_braille(r#"<math><mrow><mtext>道のり</mtext><mo>=</mo><mn>4</mn><mo>×</mo><mtext>時間</mtext></mrow></math>"#, "⠰⠶⠿⠎⠓⠶⠒⠒⠼⠙⠡⠶⠿⠿⠶");
}

// The comma between expressions side by side is not written; between values it is. A space inside of the first expression makes the space after it two.
#[test]
fn commas_01() -> Result<()> {
    // p,q
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>,</mo><mi>q</mi></mrow></math>"#, "⠰⠏⠀⠰⠟");
}

#[test]
fn commas_02() -> Result<()> {
    // p,q,r
    return test_japanese_braille(r#"<math><mrow><mi>p</mi><mo>,</mo><mi>q</mi><mo>,</mo><mi>r</mi></mrow></math>"#, "⠰⠏⠀⠰⠟⠀⠰⠗");
}

#[test]
fn commas_03() -> Result<()> {
    // t=5,s=8
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>=</mo><mn>5</mn><mo>,</mo><mi>s</mi><mo>=</mo><mn>8</mn></mrow></math>"#, "⠰⠞⠒⠒⠼⠑⠀⠰⠎⠒⠒⠼⠓");
}

#[test]
fn commas_04() -> Result<()> {
    // t=4,-4
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>=</mo><mn>4</mn><mo>,</mo><mo>−</mo><mn>4</mn></mrow></math>"#, "⠰⠞⠒⠒⠼⠙⠂⠀⠔⠼⠙");
}

#[test]
fn commas_05() -> Result<()> {
    // t=1,6,s=2
    return test_japanese_braille(r#"<math><mrow><mi>t</mi><mo>=</mo><mn>1</mn><mo>,</mo><mn>6</mn><mo>,</mo><mi>s</mi><mo>=</mo><mn>2</mn></mrow></math>"#, "⠰⠞⠒⠒⠼⠁⠂⠀⠼⠋⠀⠀⠰⠎⠒⠒⠼⠃");
}

#[test]
fn commas_06() -> Result<()> {
    // (2,7),(0,-1)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mn>2</mn><mo>,</mo><mn>7</mn><mo>)</mo><mo>,</mo><mo>(</mo><mn>0</mn><mo>,</mo><mo>−</mo><mn>1</mn><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠃⠂⠀⠼⠛⠴⠀⠀⠰⠦⠼⠚⠂⠀⠔⠼⠁⠴");
}

#[test]
fn commas_07() -> Result<()> {
    // p_1,p_2,p_3
    return test_japanese_braille(r#"<math><mrow><msub><mi>p</mi><mn>1</mn></msub><mo>,</mo><msub><mi>p</mi><mn>2</mn></msub><mo>,</mo><msub><mi>p</mi><mn>3</mn></msub></mrow></math>"#, "⠰⠏⠠⠂⠀⠰⠏⠠⠆⠀⠰⠏⠠⠒");
}

#[test]
fn commas_08() -> Result<()> {
    // 2,4,6,\dots
    return test_japanese_braille(r#"<math><mrow><mn>2</mn><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>,</mo><mo>…</mo></mrow></math>"#, "⠼⠃⠀⠼⠙⠀⠼⠋⠀⠂⠂⠂");
}

#[test]
fn commas_09() -> Result<()> {
    // p_1,p_2,\dots,p_k
    return test_japanese_braille(r#"<math><mrow><msub><mi>p</mi><mn>1</mn></msub><mo>,</mo><msub><mi>p</mi><mn>2</mn></msub><mo>,</mo><mo>…</mo><mo>,</mo><msub><mi>p</mi><mi>k</mi></msub></mrow></math>"#, "⠰⠏⠠⠂⠀⠰⠏⠠⠆⠀⠂⠂⠂⠀⠰⠏⠰⠅");
}

#[test]
fn commas_10() -> Result<()> {
    // (0,1)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>)</mo></mrow></math>"#, "⠰⠦⠼⠚⠂⠀⠼⠁⠴");
}

#[test]
fn commas_11() -> Result<()> {
    // [p,q]
    return test_japanese_braille(r#"<math><mrow><mo>[</mo><mi>p</mi><mo>,</mo><mi>q</mi><mo>]</mo></mrow></math>"#, "⠰⠠⠷⠏⠂⠀⠟⠾⠄");
}

#[test]
fn commas_12() -> Result<()> {
    // Q(3,-2)
    return test_japanese_braille(r#"<math><mrow><mi>Q</mi><mo>(</mo><mn>3</mn><mo>,</mo><mo>−</mo><mn>2</mn><mo>)</mo></mrow></math>"#, "⠰⠠⠟⠦⠼⠉⠂⠀⠔⠼⠃⠴");
}

#[test]
fn commas_13() -> Result<()> {
    // (r,s,t)
    return test_japanese_braille(r#"<math><mrow><mo>(</mo><mi>r</mi><mo>,</mo><mi>s</mi><mo>,</mo><mi>t</mi><mo>)</mo></mrow></math>"#, "⠰⠦⠗⠂⠀⠎⠂⠀⠞⠴");
}

#[test]
fn commas_14() -> Result<()> {
    // g(s,t)=0
    return test_japanese_braille(r#"<math><mrow><mi>g</mi><mo>(</mo><mi>s</mi><mo>,</mo><mi>t</mi><mo>)</mo><mo>=</mo><mn>0</mn></mrow></math>"#, "⠰⠛⠦⠎⠂⠀⠞⠴⠒⠒⠼⠚");
}

// Two or more names of points take one double capital sign, dots 6, 6. Primes and lower scripts do not end it. A lowercase name keeps the signs apart.
#[test]
fn points_01() -> Result<()> {
    // \angle PQR
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>P</mi><mi>Q</mi><mi>R</mi></mrow></math>"#, "⠰⠹⠠⠠⠏⠟⠗");
}

#[test]
fn points_02() -> Result<()> {
    // \angle PQR=\angle STU
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>P</mi><mi>Q</mi><mi>R</mi><mo>=</mo><mo>∠</mo><mi>S</mi><mi>T</mi><mi>U</mi></mrow></math>"#, "⠰⠹⠠⠠⠏⠟⠗⠒⠒⠹⠠⠠⠎⠞⠥");
}

#[test]
fn points_03() -> Result<()> {
    // \triangle PQR
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><mi>P</mi><mi>Q</mi><mi>R</mi></mrow></math>"#, "⠰⠬⠠⠠⠏⠟⠗");
}

#[test]
fn points_04() -> Result<()> {
    // \triangle PQR\sim\triangle STU
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><mi>P</mi><mi>Q</mi><mi>R</mi><mo>∽</mo><mo>△</mo><mi>S</mi><mi>T</mi><mi>U</mi></mrow></math>"#, "⠰⠬⠠⠠⠏⠟⠗⠠⠄⠬⠠⠠⠎⠞⠥");
}

#[test]
fn points_05() -> Result<()> {
    // \triangle PQR\equiv\triangle P'Q'R'
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><mi>P</mi><mi>Q</mi><mi>R</mi><mo>≡</mo><mo>△</mo><msup><mi>P</mi><mo>′</mo></msup><msup><mi>Q</mi><mo>′</mo></msup><msup><mi>R</mi><mo>′</mo></msup></mrow></math>"#, "⠰⠬⠠⠠⠏⠟⠗⠶⠶⠬⠠⠠⠏⠤⠟⠤⠗⠤");
}

#[test]
fn points_06() -> Result<()> {
    // \triangle Q_1Q_2Q_3
    return test_japanese_braille(r#"<math><mrow><mo>△</mo><msub><mi>Q</mi><mn>1</mn></msub><msub><mi>Q</mi><mn>2</mn></msub><msub><mi>Q</mi><mn>3</mn></msub></mrow></math>"#, "⠰⠬⠠⠠⠟⠠⠂⠟⠠⠆⠟⠠⠒");
}

#[test]
fn points_07() -> Result<()> {
    // \angle POx
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>P</mi><mi>O</mi><mi>x</mi></mrow></math>"#, "⠰⠹⠠⠏⠠⠕⠭");
}

#[test]
fn points_08() -> Result<()> {
    // \angle xPy
    return test_japanese_braille(r#"<math><mrow><mo>∠</mo><mi>x</mi><mi>P</mi><mi>y</mi></mrow></math>"#, "⠰⠹⠭⠠⠏⠽");
}

#[test]
fn points_09() -> Result<()> {
    // PQ\parallel ST
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mi>Q</mi><mo>∥</mo><mi>S</mi><mi>T</mi></mrow></math>"#, "⠰⠠⠠⠏⠟⠰⠆⠠⠠⠎⠞");
}

#[test]
fn points_10() -> Result<()> {
    // PQ\perp RS
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mi>Q</mi><mo>⊥</mo><mi>R</mi><mi>S</mi></mrow></math>"#, "⠰⠠⠠⠏⠟⠴⠄⠠⠠⠗⠎");
}

#[test]
fn points_11() -> Result<()> {
    // \arc{PQ}
    return test_japanese_braille(r#"<math><mover><mrow><mi>P</mi><mi>Q</mi></mrow><mo>⌒</mo></mover></math>"#, "⠰⠪⠠⠠⠏⠟");
}

#[test]
fn points_12() -> Result<()> {
    // \arc{PQ}=\arc{RS}
    return test_japanese_braille(r#"<math><mrow><mover><mrow><mi>P</mi><mi>Q</mi></mrow><mo>⌒</mo></mover><mo>=</mo><mover><mrow><mi>R</mi><mi>S</mi></mrow><mo>⌒</mo></mover></mrow></math>"#, "⠰⠪⠠⠠⠏⠟⠒⠒⠪⠠⠠⠗⠎");
}

#[test]
fn points_13() -> Result<()> {
    // \parc PQRS
    return test_japanese_braille(r#"<math><mrow><mo>▱</mo><mi>P</mi><mi>Q</mi><mi>R</mi><mi>S</mi></mrow></math>"#, "⠰⠸⠌⠌⠠⠠⠏⠟⠗⠎");
}

// Dot 3 separates the degree sign from a letter after it.
#[test]
fn separators_01() -> Result<()> {
    // \sin20\deg\cos70\deg
    return test_japanese_braille(r#"<math><mrow><mi>sin</mi><msup><mn>20</mn><mo>°</mo></msup><mi>cos</mi><msup><mn>70</mn><mo>°</mo></msup></mrow></math>"#, "⠰⠎⠊⠝⠼⠃⠚⠰⠙⠄⠉⠕⠎⠼⠛⠚⠰⠙");
}

#[test]
fn separators_02() -> Result<()> {
    // \tan15\deg\tan75\deg=1
    return test_japanese_braille(r#"<math><mrow><mi>tan</mi><msup><mn>15</mn><mo>°</mo></msup><mi>tan</mi><msup><mn>75</mn><mo>°</mo></msup><mo>=</mo><mn>1</mn></mrow></math>"#, "⠰⠞⠁⠝⠼⠁⠑⠰⠙⠄⠞⠁⠝⠼⠛⠑⠰⠙⠒⠒⠼⠁");
}

#[test]
fn separators_03() -> Result<()> {
    // 30\deg+k
    return test_japanese_braille(r#"<math><mrow><msup><mn>30</mn><mo>°</mo></msup><mo>+</mo><mi>k</mi></mrow></math>"#, "⠼⠉⠚⠰⠙⠢⠅");
}

// A colon has a space after it. In a ratio it has no space.
#[test]
fn colons_01() -> Result<()> {
    // g:P\to Q
    return test_japanese_braille(r#"<math><mrow><mi>g</mi><mo>:</mo><mi>P</mi><mo>→</mo><mi>Q</mi></mrow></math>"#, "⠰⠛⠐⠂⠀⠠⠏⠀⠒⠕⠀⠠⠟");
}

#[test]
fn colons_02() -> Result<()> {
    // 5:8=k:16
    return test_japanese_braille(r#"<math><mrow><mn>5</mn><mo>:</mo><mn>8</mn><mo>=</mo><mi>k</mi><mo>:</mo><mn>16</mn></mrow></math>"#, "⠼⠑⠐⠂⠼⠓⠒⠒⠅⠐⠂⠼⠁⠋");
}

// Norms, and marks above and below.
#[test]
fn norms_and_marks_01() -> Result<()> {
    // \norm{u}
    return test_japanese_braille(r#"<math><mrow><mo>‖</mo><mi>u</mi><mo>‖</mo></mrow></math>"#, "⠰⠳⠳⠥⠳⠳");
}

#[test]
fn norms_and_marks_02() -> Result<()> {
    // \norm{u+v}
    return test_japanese_braille(r#"<math><mrow><mo>‖</mo><mrow><mi>u</mi><mo>+</mo><mi>v</mi></mrow><mo>‖</mo></mrow></math>"#, "⠰⠳⠳⠥⠢⠧⠳⠳");
}

#[test]
fn norms_and_marks_03() -> Result<()> {
    // \norm{u}^2
    return test_japanese_braille(r#"<math><msup><mrow><mo>‖</mo><mi>u</mi><mo>‖</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠳⠳⠥⠳⠳⠣");
}

#[test]
fn norms_and_marks_04() -> Result<()> {
    // \hat{p}
    return test_japanese_braille(r#"<math><mover accent="true"><mi>p</mi><mo>^</mo></mover></math>"#, "⠰⠏⠈⠓");
}

#[test]
fn norms_and_marks_05() -> Result<()> {
    // \tilde{p}
    return test_japanese_braille(r#"<math><mover accent="true"><mi>p</mi><mo>~</mo></mover></math>"#, "⠰⠏⠈⠒");
}

#[test]
fn norms_and_marks_06() -> Result<()> {
    // \dot{p}
    return test_japanese_braille(r#"<math><mover accent="true"><mi>p</mi><mo>˙</mo></mover></math>"#, "⠰⠏⠈⠄");
}

#[test]
fn norms_and_marks_07() -> Result<()> {
    // \ring{P}
    return test_japanese_braille(r#"<math><mover accent="true"><mi>P</mi><mo>˚</mo></mover></math>"#, "⠰⠠⠏⠈⠂");
}

#[test]
fn norms_and_marks_08() -> Result<()> {
    // \under{p}
    return test_japanese_braille(r#"<math><munder><mi>p</mi><mo>_</mo></munder></math>"#, "⠰⠏⠠⠤");
}

#[test]
fn norms_and_marks_09() -> Result<()> {
    // \hat{p+q}
    return test_japanese_braille(r#"<math><mover accent="true"><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow><mo>^</mo></mover></math>"#, "⠰⠦⠏⠢⠟⠴⠈⠓");
}

#[test]
fn norms_and_marks_10() -> Result<()> {
    // P^\star
    return test_japanese_braille(r#"<math><msup><mi>P</mi><mo>*</mo></msup></math>"#, "⠰⠠⠏⠘⠣");
}

#[test]
fn norms_and_marks_11() -> Result<()> {
    // \bar{p}+\hat{q}
    return test_japanese_braille(r#"<math><mrow><mover><mi>p</mi><mo>¯</mo></mover><mo>+</mo><mover accent="true"><mi>q</mi><mo>^</mo></mover></mrow></math>"#, "⠰⠏⠈⠉⠢⠟⠈⠓");
}

// Symbols for logic and for later courses.
#[test]
fn university_symbols_01() -> Result<()> {
    // s\lor t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>∨</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠀⠼⠀⠞");
}

#[test]
fn university_symbols_02() -> Result<()> {
    // s\land t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>∧</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠀⠹⠀⠞");
}

#[test]
fn university_symbols_03() -> Result<()> {
    // \lnot s
    return test_japanese_braille(r#"<math><mrow><mo>¬</mo><mi>s</mi></mrow></math>"#, "⠰⠲⠎");
}

#[test]
fn university_symbols_04() -> Result<()> {
    // \forall t
    return test_japanese_braille(r#"<math><mrow><mo>∀</mo><mi>t</mi></mrow></math>"#, "⠰⠨⠄⠞");
}

#[test]
fn university_symbols_05() -> Result<()> {
    // \exists t
    return test_japanese_braille(r#"<math><mrow><mo>∃</mo><mi>t</mi></mrow></math>"#, "⠰⠨⠢⠞");
}

#[test]
fn university_symbols_06() -> Result<()> {
    // s\prec t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>≺</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠔⠔⠞");
}

#[test]
fn university_symbols_07() -> Result<()> {
    // s\succ t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>≻</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠢⠢⠞");
}

#[test]
fn university_symbols_08() -> Result<()> {
    // s\rel t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>∼</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠤⠞");
}

#[test]
fn university_symbols_09() -> Result<()> {
    // s\aapprox t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>≈</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠤⠐⠤⠞");
}

#[test]
fn university_symbols_10() -> Result<()> {
    // s\cong t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>≅</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠤⠒⠒⠞");
}

#[test]
fn university_symbols_11() -> Result<()> {
    // s\simeq t
    return test_japanese_braille(r#"<math><mrow><mi>s</mi><mo>≃</mo><mi>t</mi></mrow></math>"#, "⠰⠎⠐⠤⠒⠞");
}

#[test]
fn university_symbols_12() -> Result<()> {
    // P\oplus Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊕</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠀⠢⠀⠠⠟");
}

#[test]
fn university_symbols_13() -> Result<()> {
    // P\ominus Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊖</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠀⠔⠀⠠⠟");
}

#[test]
fn university_symbols_14() -> Result<()> {
    // P\otimes Q
    return test_japanese_braille(r#"<math><mrow><mi>P</mi><mo>⊗</mo><mi>Q</mi></mrow></math>"#, "⠰⠠⠏⠀⠡⠀⠠⠟");
}

#[test]
fn university_symbols_15() -> Result<()> {
    // \frac{\partial g}{\partial t}
    return test_japanese_braille(r#"<math><mfrac><mrow><mo>∂</mo><mi>g</mi></mrow><mrow><mo>∂</mo><mi>t</mi></mrow></mfrac></math>"#, "⠰⠷⠫⠛⠌⠫⠞⠾");
}

#[test]
fn university_symbols_16() -> Result<()> {
    // \nabla g
    return test_japanese_braille(r#"<math><mrow><mo>∇</mo><mi>g</mi></mrow></math>"#, "⠰⠨⠚⠛");
}

#[test]
fn university_symbols_17() -> Result<()> {
    // \aleph_0
    return test_japanese_braille(r#"<math><msub><mo>ℵ</mo><mn>0</mn></msub></math>"#, "⠰⠨⠓⠠⠴");
}

#[test]
fn university_symbols_18() -> Result<()> {
    // \w{アイ}\Implies t=0
    return test_japanese_braille(r#"<math><mrow><mtext>アイ</mtext><mo>⇒</mo><mi>t</mi><mo>=</mo><mn>0</mn></mrow></math>"#, "⠰⠶⠁⠃⠶⠀⠒⠒⠕⠀⠞⠒⠒⠼⠚");
}

// Percent.
#[test]
fn percent_01() -> Result<()> {
    // 25\pct
    return test_japanese_braille(r#"<math><mrow><mn>25</mn><mo>%</mo></mrow></math>"#, "⠼⠃⠑⠰⠏");
}

#[test]
fn percent_02() -> Result<()> {
    // 12.5\pct
    return test_japanese_braille(r#"<math><mrow><mn>12.5</mn><mo>%</mo></mrow></math>"#, "⠼⠁⠃⠂⠑⠰⠏");
}

// Typefaces are not distinguished.
#[test]
fn typefaces_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn mathvariant="bold">47</mn></math>"#, "⠼⠙⠛");
}

#[test]
fn typefaces_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>𝟒𝟕</mn></math>"#, "⠼⠙⠛");
}

#[test]
fn typefaces_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="italic">β</mi></math>"#, "⠰⠈⠃");
}

#[test]
fn typefaces_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="bold">Δ</mi></math>"#, "⠰⠨⠙");
}

#[test]
fn typefaces_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="bold">ω</mi></math>"#, "⠰⠈⠺");
}

#[test]
fn typefaces_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="bold">Ω</mi></math>"#, "⠰⠨⠺");
}

#[test]
fn typefaces_07() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>𝛁</mi><mi>g</mi></math>"#, "⠰⠨⠚⠛");
}

#[test]
fn typefaces_08() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="bold">u</mi><mo>+</mo><mi mathvariant="double-struck">Q</mi></math>"#, "⠰⠥⠢⠠⠟");
}

#[test]
fn typefaces_09() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>𝚤</mi></math>"#, "⠰⠊");
}

#[test]
fn typefaces_10() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>𝜙</mi></math>"#, "⠰⠈⠋");
}

// Dot 2 comes before the repeating part of a decimal.
#[test]
fn repeating_decimals_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>0.</mn><mover accent="true"><mn>7</mn><mo>˙</mo></mover></math>"#, "⠼⠚⠂⠂⠛");
}

#[test]
fn repeating_decimals_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>2.5</mn><mover accent="true"><mn>8</mn><mo>˙</mo></mover></math>"#, "⠼⠃⠂⠑⠂⠓");
}

#[test]
fn repeating_decimals_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>0.</mn><mover accent="true"><mn>1</mn><mo>˙</mo></mover><mn>4</mn><mover accent="true"><mn>6</mn><mo>˙</mo></mover></math>"#, "⠼⠚⠂⠂⠁⠙⠋");
}

#[test]
fn repeating_decimals_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>0.</mn><mover accent="true"><mn>2</mn><mo>˙</mo></mover><mover accent="true"><mn>7</mn><mo>˙</mo></mover><mo>+</mo><mn>5</mn></math>"#, "⠼⠚⠂⠂⠃⠛⠢⠼⠑");
}

#[test]
fn repeating_decimals_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>0.7̇</mn></math>"#, "⠼⠚⠂⠂⠛");
}

// Absolute values and norms written with other characters.
#[test]
fn bars_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="normal">∣</mi><mi>t</mi><mi mathvariant="normal">∣</mi></math>"#, "⠰⠳⠞⠳");
}

#[test]
fn bars_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mo>∣</mo><mi>t</mi><mo>∣</mo><mo>=</mo><mn>5</mn></math>"#, "⠰⠳⠞⠳⠒⠒⠼⠑");
}

#[test]
fn bars_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mo>∥</mo><mi>p</mi><mo>+</mo><mi>q</mi><mo>∥</mo><mo>≤</mo><mo>∥</mo><mi>p</mi><mo>∥</mo><mo>+</mo><mo>∥</mo><mi>q</mi><mo>∥</mo></math>"#, "⠰⠳⠳⠏⠢⠟⠳⠳⠖⠖⠳⠳⠏⠳⠳⠢⠳⠳⠟⠳⠳");
}

#[test]
fn bars_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>m</mi><mo>∥</mo><mi>n</mi><mo>,</mo><mi>n</mi><mo>∥</mo><mi>k</mi></math>"#, "⠰⠍⠰⠆⠝⠀⠰⠝⠰⠆⠅");
}

// The order is lower script, primes, upper script.
#[test]
fn primes_and_powers_01() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mi>g</mi><mrow><mo>′</mo><mn>2</mn></mrow></msup></math>"#, "⠰⠛⠤⠣");
}

#[test]
fn primes_and_powers_02() -> Result<()> {
    return test_japanese_braille(r#"<math><msubsup><mi>g</mi><mn>1</mn><mrow><mo>′</mo><mn>2</mn></mrow></msubsup></math>"#, "⠰⠛⠠⠂⠤⠣");
}

#[test]
fn primes_and_powers_03() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mi>g</mi><mrow><mo>′</mo><mi>n</mi></mrow></msup></math>"#, "⠰⠛⠤⠘⠝");
}

#[test]
fn primes_and_powers_04() -> Result<()> {
    return test_japanese_braille(r#"<math><msubsup><mi>p</mi><mn>1</mn><mo>*</mo></msubsup></math>"#, "⠰⠏⠠⠂⠘⠣");
}

// Limits of integration can also be written above and below.
#[test]
fn limits_above_and_below_01() -> Result<()> {
    return test_japanese_braille(r#"<math><munderover><mo>∫</mo><mn>2</mn><mn>5</mn></munderover><mi>t</mi><mi>d</mi><mi>t</mi></math>"#, "⠰⠮⠰⠼⠃⠀⠼⠑⠀⠞⠙⠞");
}

// One word can be split into several elements, and signs end a word.
#[test]
fn split_words_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>速</mi><mi>さ</mi></math>"#, "⠰⠶⠿⠱⠶");
}

#[test]
fn split_words_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>よこ×たて</mtext></math>"#, "⠰⠶⠜⠪⠶⠡⠶⠕⠟⠶");
}

#[test]
fn split_words_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>はば÷2.5</mtext></math>"#, "⠰⠶⠥⠐⠥⠶⠌⠌⠼⠃⠂⠑");
}

#[test]
fn split_words_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>点Pと</mtext></math>"#, "⠰⠶⠿⠰⠠⠏⠀⠞⠶");
}

#[test]
fn split_words_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>点Pは</mtext></math>"#, "⠰⠶⠿⠰⠠⠏⠀⠄⠶");
}

#[test]
fn split_words_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>はは</mtext></math>"#, "⠰⠶⠥⠥⠶");
}

#[test]
fn split_words_07() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>点PQの</mtext></math>"#, "⠰⠶⠿⠰⠠⠠⠏⠟⠀⠎⠶");
}

#[test]
fn split_words_08() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>Sミリ</mtext></math>"#, "⠰⠶⠰⠠⠎⠤⠷⠓⠶");
}

#[test]
fn split_words_09() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>広さ（cm²）</mtext></math>"#, "⠰⠶⠿⠱⠶⠦⠉⠍⠣⠴");
}

#[test]
fn split_words_10() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>フィート</mtext></math>"#, "⠰⠶⠢⠧⠒⠞⠶");
}

#[test]
fn split_words_11() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>ティー。</mtext></math>"#, "⠰⠶⠈⠗⠒⠲⠶");
}

// Characters that are written like others.
#[test]
fn other_characters_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>t</mi><mo>⩽</mo><mn>4</mn></math>"#, "⠰⠞⠖⠖⠼⠙");
}

#[test]
fn other_characters_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>t</mi><mo>⩾</mo><mn>4</mn></math>"#, "⠰⠞⠲⠲⠼⠙");
}

#[test]
fn other_characters_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mo>〔</mo><mi>p</mi><mo>〕</mo></math>"#, "⠰⠠⠷⠏⠾⠄");
}

#[test]
fn other_characters_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>２５</mn><mo>＋</mo><mi>ｔ</mi></math>"#, "⠼⠃⠑⠢⠞");
}

#[test]
fn other_characters_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>m</mi><mo>⟂</mo><mi>n</mi></math>"#, "⠰⠍⠴⠄⠝");
}

#[test]
fn other_characters_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>20</mn><mi>℃</mi></math>"#, "⠼⠃⠚⠰⠙⠠⠉");
}

// Characters that are not in the rules.
#[test]
fn unknown_characters_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>p</mi><mo>⨿</mo><mi>q</mi></math>"#, "⠰⠏⠸⠿⠟");
}

#[test]
fn unknown_characters_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="bold">é</mi></math>"#, "⠰⠸⠿");
}

#[test]
fn unknown_characters_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>A</mi><mo>\</mo><mi>x</mi><mi>b</mi><mi>c</mi><mi>d</mi><mi>e</mi></math>"#, "⠰⠠⠁⠸⠿⠭⠃⠉⠙⠑");
}

// Radicals, and lines through an expression.
#[test]
fn enclosures_01() -> Result<()> {
    return test_japanese_braille(r#"<math><menclose notation="radical"><mi>t</mi><mo>+</mo><mn>4</mn></menclose></math>"#, "⠰⠜⠦⠞⠢⠼⠙⠴");
}

#[test]
fn enclosures_02() -> Result<()> {
    return test_japanese_braille(r#"<math><menclose notation="updiagonalstrike"><mn>8</mn></menclose></math>"#, "⠰⠸⠿⠦⠼⠓⠴");
}

// Names of points with scripts.
#[test]
fn names_with_scripts_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mo>△</mo><mi>P</mi><msub><mi>Q</mi><mn>12</mn></msub><mi>R</mi></math>"#, "⠰⠬⠠⠠⠏⠟⠰⠼⠁⠃⠠⠗");
}

#[test]
fn names_with_scripts_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mover><mrow><mi>P</mi><msup><mi>Q</mi><mo>′</mo></msup></mrow><mo>→</mo></mover></math>"#, "⠰⠠⠠⠏⠟⠤⠈⠒⠕");
}

#[test]
fn names_with_scripts_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mover><mrow><mi>P</mi><msub><mi>Q</mi><mn>1</mn></msub></mrow><mo>→</mo></mover></math>"#, "⠰⠠⠠⠏⠟⠠⠂⠈⠒⠕");
}

// An expression with a script needs parentheses if the source has none.
#[test]
fn scripts_on_expressions_01() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow><mn>2</mn></msup></math>"#, "⠰⠦⠏⠢⠟⠴⠣");
}

#[test]
fn scripts_on_expressions_02() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mrow><mo>(</mo><mi>p</mi><mo>+</mo><mi>q</mi><mo>)</mo></mrow><mn>2</mn></msup></math>"#, "⠰⠦⠏⠢⠟⠴⠣");
}

#[test]
fn scripts_on_expressions_03() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><msqrt><mi>t</mi></msqrt><mn>3</mn></msup></math>"#, "⠰⠦⠜⠞⠴⠩");
}

#[test]
fn scripts_on_expressions_04() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><msup><mi>t</mi><mn>2</mn></msup><mi>n</mi></msup></math>"#, "⠰⠦⠞⠣⠴⠘⠝");
}

#[test]
fn scripts_on_expressions_05() -> Result<()> {
    return test_japanese_braille(r#"<math><msub><mrow><mi>p</mi><mi>q</mi></mrow><mi>n</mi></msub></math>"#, "⠰⠦⠏⠟⠴⠰⠝");
}

#[test]
fn scripts_on_expressions_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mmultiscripts><mi>p</mi><none/><mo>′</mo></mmultiscripts></math>"#, "⠰⠏⠤");
}

#[test]
fn scripts_on_expressions_07() -> Result<()> {
    return test_japanese_braille(r#"<math><mmultiscripts><mi>B</mi><none/><mn>2</mn><mprescripts/><none/><mi>t</mi></mmultiscripts></math>"#, "⠰⠘⠞⠠⠃⠣");
}

// Kana that depend on the next one, combining marks, and other signs.
#[test]
fn more_words_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>キ</mtext><mtext>ャ</mtext></math>"#, "⠰⠶⠈⠡⠶");
}

#[test]
fn more_words_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>じ</mi><mi>ょ</mi><mi>う</mi><mi>げ</mi></math>"#, "⠰⠶⠘⠺⠒⠐⠫⠶");
}

#[test]
fn more_words_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>ガ</mtext></math>"#, "⠰⠶⠐⠡⠶");
}

#[test]
fn more_words_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>よこ⋅たて</mtext></math>"#, "⠰⠶⠜⠪⠶⠄⠶⠕⠟⠶");
}

#[test]
fn more_words_05() -> Result<()> {
    return test_japanese_braille(r#"<math><menclose notation="radical updiagonalstrike"><mi>t</mi></menclose></math>"#, "⠰⠸⠿⠦⠜⠦⠞⠴⠴");
}

#[test]
fn more_words_06() -> Result<()> {
    return test_japanese_braille(r#"<math><msqrt><mtext>よこ＋たて</mtext></msqrt></math>"#, "⠰⠜⠦⠶⠜⠪⠶⠢⠶⠕⠟⠶⠴");
}

// A unit takes one indicator.
#[test]
fn units_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>6</mn><mi mathvariant="normal">m</mi></math>"#, "⠼⠋⠰⠍");
}

#[test]
fn units_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>u</mi><mo>=</mo><mn>4.5</mn><mi mathvariant="normal">m</mi><mo>/</mo><mi mathvariant="normal">s</mi></math>"#, "⠰⠥⠒⠒⠼⠙⠂⠑⠰⠍⠌⠎");
}

#[test]
fn units_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>7</mn><mi mathvariant="normal">N</mi><mo>·</mo><mi mathvariant="normal">m</mi></math>"#, "⠼⠛⠰⠠⠝⠄⠍");
}

#[test]
fn units_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>7</mn><mtext> kg</mtext></math>"#, "⠼⠛⠰⠅⠛");
}

#[test]
fn units_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>7</mn><mi mathvariant="normal">m</mi><msup><mi mathvariant="normal">s</mi><mrow><mo>-</mo><mn>2</mn></mrow></msup></math>"#, "⠼⠛⠰⠍⠄⠎⠘⠦⠔⠼⠃⠴");
}

#[test]
fn units_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mi>㎡</mi></math>"#, "⠼⠑⠰⠍⠣");
}

#[test]
fn units_07() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>15</mn><mo>%</mo></math>"#, "⠼⠁⠑⠰⠏");
}

#[test]
fn units_08() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>6</mn><mtext>km/h</mtext></math>"#, "⠼⠋⠰⠅⠍⠌⠓");
}

#[test]
fn units_09() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>6</mn><mi>mm</mi><mo>+</mo><mn>2</mn><mi>mm</mi></math>"#, "⠼⠋⠰⠍⠍⠢⠼⠃⠰⠍⠍");
}

#[test]
fn units_10() -> Result<()> {
    return test_japanese_braille(r#"<math><mi mathvariant="normal" intent=":unit">kg</mi></math>"#, "⠰⠅⠛");
}

#[test]
fn units_11() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>8</mn><mi mathvariant="normal" intent=":unit">μm</mi></math>"#, "⠼⠓⠰⠈⠍⠍");
}

// A unit in print brackets is in the brackets for words, and one after a variable is in unit brackets.
#[test]
fn units_in_brackets_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>u</mi><mo>=</mo><mn>4</mn><mo>[</mo><mi mathvariant="normal">m</mi><mo>/</mo><mi mathvariant="normal">s</mi><mo>]</mo></math>"#, "⠰⠥⠒⠒⠼⠙⠶⠰⠍⠌⠎⠶");
}

#[test]
fn units_in_brackets_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>t</mi><mi mathvariant="normal" intent=":unit">s</mi></math>"#, "⠰⠞⠐⠶⠎⠶⠂");
}

#[test]
fn units_in_brackets_03() -> Result<()> {
    return test_japanese_braille(r#"<math><msub><mi>t</mi><mn>1</mn></msub><mi mathvariant="normal" intent=":unit">s</mi></math>"#, "⠰⠞⠠⠂⠐⠶⠎⠶⠂");
}

#[test]
fn units_in_brackets_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>3</mn><mi mathvariant="normal">J</mi><mo>/</mo><mo>(</mo><mi mathvariant="normal">kg</mi><mo>·</mo><mi mathvariant="normal">K</mi><mo>)</mo></math>"#, "⠼⠉⠰⠠⠚⠌⠦⠅⠛⠄⠠⠅⠴");
}

// A unit in kana takes an indicator only in a longer unit.
#[test]
fn units_in_kana_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>2</mn><mtext intent=":unit">リットル</mtext></math>"#, "⠼⠃⠶⠓⠂⠞⠙⠶");
}

#[test]
fn units_in_kana_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>2</mn><mtext intent=":unit">グラム</mtext><mo>/</mo><mi mathvariant="normal" intent=":unit">L</mi></math>"#, "⠼⠃⠰⠶⠐⠩⠑⠽⠶⠌⠠⠇");
}

// A syllable can be split into two elements, but not between the parts of a fraction.
#[test]
fn split_syllables_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>シ</mtext><mtext>ョ+1</mtext></math>"#, "⠰⠶⠈⠺⠶⠢⠼⠁");
}

#[test]
fn split_syllables_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mfrac><mtext>コ</mtext><mtext>ウ</mtext></mfrac></math>"#, "⠰⠷⠶⠪⠶⠌⠶⠉⠶⠾");
}

// The same script written in different ways.
#[test]
fn more_scripts_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mmultiscripts><mi>g</mi><none/><mrow><mo>′</mo><mn>2</mn></mrow></mmultiscripts></math>"#, "⠰⠛⠤⠣");
}

#[test]
fn more_scripts_02() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mmultiscripts><mi>t</mi><none/><mn>2</mn></mmultiscripts><mn>3</mn></msup></math>"#, "⠰⠦⠞⠣⠴⠩");
}

#[test]
fn more_scripts_03() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mtext>はば+2</mtext><mn>2</mn></msup></math>"#, "⠰⠦⠶⠥⠐⠥⠶⠢⠼⠃⠴⠣");
}

// What follows a unit is not part of it.
#[test]
fn ends_of_units_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>3</mn><mi mathvariant="normal" intent=":unit">m</mi><mi>x</mi></math>"#, "⠼⠉⠐⠶⠍⠶⠂⠭");
}

#[test]
fn ends_of_units_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>20</mn><mo>%</mo><mi>x</mi></math>"#, "⠼⠃⠚⠐⠶⠏⠶⠂⠭");
}

#[test]
fn ends_of_units_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>x</mi><mi>㏑</mi><mi>y</mi></math>"#, "⠰⠭⠇⠝⠽");
}

#[test]
fn ends_of_units_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>2</mn><mi mathvariant="normal">m</mi><mn>30</mn><mi>cm</mi></math>"#, "⠼⠃⠰⠍⠼⠉⠚⠰⠉⠍");
}

#[test]
fn ends_of_units_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mtext>km／h</mtext></math>"#, "⠼⠑⠰⠅⠍⠌⠓");
}

#[test]
fn ends_of_units_06() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mtext>m/s²</mtext></math>"#, "⠼⠑⠰⠍⠌⠎⠣");
}

// Parentheses that group units for a root or a script stay as they are.
#[test]
fn grouped_units_01() -> Result<()> {
    return test_japanese_braille(r#"<math><msqrt><mrow><mi mathvariant="normal" intent=":unit">m</mi><mo>/</mo><mi mathvariant="normal" intent=":unit">s</mi></mrow></msqrt></math>"#, "⠰⠜⠦⠰⠍⠌⠎⠴");
}

#[test]
fn grouped_units_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><msup><mrow><mo>(</mo><mrow><mi mathvariant="normal" intent=":unit">m</mi><mo>/</mo><mi mathvariant="normal" intent=":unit">s</mi></mrow><mo>)</mo></mrow><mn>2</mn></msup></math>"#, "⠼⠑⠦⠰⠍⠌⠎⠴⠣");
}

#[test]
fn grouped_units_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mo>[</mo><mi mathvariant="normal" intent=":unit">N</mi><mo>·</mo><msup><mi mathvariant="normal" intent=":unit">m</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup><mo>]</mo></math>"#, "⠼⠑⠶⠰⠠⠝⠄⠍⠘⠷⠼⠁⠌⠼⠃⠾⠶");
}

#[test]
fn grouped_units_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mo>[</mo><mtext intent=":unit">N·m</mtext><mo>]</mo></math>"#, "⠼⠑⠶⠰⠠⠝⠄⠍⠶");
}

// A unit in brackets does not need an intent.
#[test]
fn more_units_in_brackets_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>l</mi><mo>[</mo><mi mathvariant="normal">m</mi><mo>]</mo></math>"#, "⠰⠇⠶⠰⠍⠶");
}

#[test]
fn more_units_in_brackets_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>F</mi><mo>[</mo><mi mathvariant="normal">N</mi><mo>]</mo></math>"#, "⠰⠠⠋⠶⠰⠠⠝⠶");
}

#[test]
fn more_units_in_brackets_03() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>x</mi><mo>[</mo><msup><mi>cm</mi><mn>2</mn></msup><mo>]</mo></math>"#, "⠰⠭⠶⠰⠉⠍⠣⠶");
}

#[test]
fn more_units_in_brackets_04() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>x</mi><mo>［</mo><mi>cm</mi><mo>］</mo></math>"#, "⠰⠭⠶⠰⠉⠍⠶");
}

#[test]
fn more_units_in_brackets_05() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>f</mi><mo>[</mo><mi>m</mi><mo>]</mo></math>"#, "⠰⠋⠠⠷⠍⠾⠄");
}

// A unit in kana is enclosed only once.
#[test]
fn kana_units_after_variables_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mi>x</mi><mtext intent=":unit">グラム</mtext></math>"#, "⠰⠭⠶⠐⠩⠑⠽⠶");
}

#[test]
fn kana_units_after_variables_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>3</mn><mo>[</mo><mtext intent=":unit">モル</mtext><mo>]</mo></math>"#, "⠼⠉⠶⠾⠙⠶");
}

// A syllable is not written twice.
#[test]
fn voicing_mark_in_its_own_element_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>キ</mtext><mtext>&#x3099;</mtext><mtext>ャ</mtext></math>"#, "⠰⠶⠘⠡⠶");
}

#[test]
fn voicing_mark_in_its_own_element_02() -> Result<()> {
    return test_japanese_braille(r#"<math><msup><mtext>[たて+1]</mtext><mn>2</mn></msup></math>"#, "⠰⠠⠷⠶⠕⠟⠶⠢⠼⠁⠾⠄⠣");
}

// The division slash is written like the ordinary one.
#[test]
fn division_slash_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mn>5</mn><mtext>m∕s</mtext></math>"#, "⠼⠑⠰⠍⠌⠎");
}

// Square brackets around a unit are always print brackets.
#[test]
fn square_brackets_in_roots_01() -> Result<()> {
    return test_japanese_braille(r#"<math><msqrt><mrow><mo>[</mo><mi mathvariant="normal" intent=":unit">cm</mi><mo>]</mo></mrow></msqrt></math>"#, "⠰⠜⠶⠰⠉⠍⠶");
}

// Highlighting a part of the expression must not change the braille (except for dots 7 and 8).
#[test]
fn highlighting_keeps_the_braille() -> Result<()> {
    init_panic_handler();
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "en")?;
    set_preference("BrailleCode", "Japanese")?;
    for mathml in [
        "<math id='0'><mrow id='1'><mo id='2'>∠</mo><mi id='3'>P</mi><mi id='4'>O</mi><mi id='5'>x</mi></mrow></math>",
        "<math id='0'><mrow id='1'><mo id='2'>△</mo><msub id='3'><mi id='4'>P</mi><mn id='5'>1</mn></msub><msup id='6'><mi id='7'>Q</mi><mo id='8'>′</mo></msup><mi id='9'>R</mi></mrow></math>",
        "<math id='0'><mrow id='1'><mi id='2'>p</mi><mo id='3'>⨿</mo><mi id='4'>q</mi><mo id='5'>=</mo><mi id='6'>r</mi><mo id='7'>⨿</mo><mn id='8'>12</mn></mrow></math>",
        "<math id='0'><mrow id='1'><mtext id='2'>シ</mtext><mtext id='3'>ョ</mtext></mrow></math>",
        "<math id='0'><mrow id='1'><mn id='2'>4</mn><mrow id='3'><mo id='4'>[</mo><mi id='5' intent=':unit'>cm</mi><mo id='6'>]</mo></mrow></mrow></math>",
        "<math id='0'><mrow id='1'><mi id='2'>t</mi><mi id='3' intent=':unit'>s</mi></mrow></math>",
        "<math id='0'><mrow id='1'><mn id='2'>4</mn><mrow id='3'><mo id='4'>[</mo><mtext id='5' intent=':unit'>グラム</mtext><mo id='6'>]</mo></mrow></mrow></math>",
        "<math id='0'><msqrt id='1'><mrow id='2'><mi id='3' intent=':unit'>m</mi><mo id='4'>/</mo><mi id='5' intent=':unit'>s</mi></mrow></msqrt></math>",
        "<math id='0'><mrow id='1'><mtext id='2'>はば</mtext><mo id='3'>=</mo><mfrac id='4'><mn id='5'>𝟑</mn><mi id='6'>β</mi></mfrac></mrow></math>",
    ] {
        set_mathml(mathml)?;
        set_preference("BrailleNavHighlight", "Off")?;
        let expected = get_braille("")?;
        for style in ["FirstChar", "EndPoints", "All"] {
            set_preference("BrailleNavHighlight", style)?;
            for id in '0'..='9' {
                if !mathml.contains(&format!("id='{id}'")) {
                    continue;
                }
                let braille = get_braille(id.to_string())?;
                assert!(id == '0' || braille != expected, "no highlight for id {id} in {mathml}");
                let braille = braille.chars().map(|ch| char::from_u32(ch as u32 & !0xC0).unwrap()).collect::<String>();
                assert_eq!(braille, expected, "{style}, id {id} in {mathml}");
            }
        }
    }
    return Ok(());
}

// "は" and "へ" are particles after a letter or on their own, but not at the start of a word that follows a space.
#[test]
fn particles_and_spaces_01() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>たて はば</mtext></math>"#, "⠰⠶⠕⠟⠀⠥⠐⠥⠶");
}

#[test]
fn particles_and_spaces_02() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>点Aへ</mtext></math>"#, "⠰⠶⠿⠰⠠⠁⠀⠋⠶");
}

// Letters that are split into two elements have the same braille as "辺AB".
#[test]
fn split_letters_in_words() -> Result<()> {
    return test_japanese_braille(r#"<math><mtext>辺A</mtext><mtext>Bの</mtext></math>"#, "⠰⠶⠿⠰⠠⠠⠁⠃⠀⠎⠶");
}

// Hiragana after a letter is a particle, also if the letter is at the end of the element before it.
#[test]
fn split_particle_after_letter() -> Result<()> {
    test_japanese_braille(r#"<math><mtext>点Aの</mtext></math>"#, "⠰⠶⠿⠰⠠⠁⠀⠎⠶")?;
    test_japanese_braille(r#"<math><mtext>点A</mtext><mtext>の</mtext></math>"#, "⠰⠶⠿⠰⠠⠁⠀⠎⠶")?;
    return test_japanese_braille(r#"<math><mtext>点A</mtext><mtext>は</mtext></math>"#, "⠰⠶⠿⠰⠠⠁⠀⠄⠶");
}

#[test]
fn greek_letter_in_words() -> Result<()> {
    test_japanese_braille(r#"<math><mtext>角αの</mtext></math>"#, "⠰⠶⠿⠰⠈⠁⠀⠎⠶")?;
    return test_japanese_braille(r#"<math><mtext>角Δ</mtext></math>"#, "⠰⠶⠿⠰⠨⠙⠶");
}
