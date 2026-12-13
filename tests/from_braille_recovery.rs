//! Checks braille input that someone is still typing, and braille input with a mistake in it.
//!
//! The braille is that of the tests in `tests/FromBraille/Nemeth` and `tests/FromBraille/UEB`, and the ASCIIMath and LaTeX are
//! those of the tests in `tests/FromBraille/ASCIIMath` and `tests/FromBraille/LaTeX`.
//! * Every beginning of it is what the parser gets while someone types it.
//! * Every version with one cell (or character) deleted or replaced is input with a mistake.
//!
//! The parser must return MathML for all of them, and must not lose what the rest of the input says.
//! `partial.rs` in the Nemeth and UEB directories has tests for what the MathML should be.
#![cfg(feature = "from-braille")]
#![allow(clippy::needless_return)]

mod common;

use common::*;
use libmathcat::parser::Braille_to_MathML;
use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

/// The braille (or ASCIIMath or LaTeX) in the input tests for `code`
fn braille_of_tests(code: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/FromBraille").join(code);
    let files = match code {
        "UEB" => vec!["iceb.rs", "other.rs", "typeface.rs"],
        "ASCIIMath" | "LaTeX" => vec!["augenbit.rs", "other.rs"],
        _ => vec!["chemistry.rs", "other.rs", "rules.rs", "typeface.rs"],
    };
    // ASCIIMath and LaTeX are in a raw string, or a plain one, after `expr`
    let is_text = code == "ASCIIMath" || code == "LaTeX";
    let literal = if is_text { Regex::new(r##"expr,\s*(?:r#"(.*?)"#|r"([^"]*)"|"([^"\\]*)")"##) } else { Regex::new("\"([⠀-⣿]+)\"") }.unwrap();
    let mut all = BTreeSet::new();
    for file in files {
        let contents = std::fs::read_to_string(dir.join(file)).unwrap();
        all.extend(literal.captures_iter(&contents).map(|c| c.iter().skip(1).flatten().next().unwrap().as_str().to_string()));
    }
    let least = if is_text { 40 } else { 250 };
    assert!(all.len() > least, "Only {} braille strings were found. Is the regular expression out of date?", all.len());
    return all.into_iter().collect();
}

/// The MathML for `braille`. An error is added to `problems`.
fn parse(code: &str, braille: &str, problems: &mut Vec<String>) -> String {
    return Braille_to_MathML(braille, code).unwrap_or_else(|e| {
        problems.push(format!("{braille}: {e}"));
        return String::new();
    });
}

/// The number of letters, digits, and braille cells in the text of `mathml`.
fn count_content(mathml: &str) -> usize {
    let character = Regex::new("&#x([0-9A-F]+);").unwrap();
    let text = character.replace_all(mathml, |c: &regex::Captures| {
        char::from_u32(u32::from_str_radix(&c[1], 16).unwrap()).unwrap().to_string()
    });
    let text = Regex::new("<[^>]*>|&[a-z]+;").unwrap().replace_all(&text, "").to_string();
    return text.chars().filter(|ch| ch.is_alphanumeric() || matches!(ch, '⠀'..='⣿')).count();
}

/// MathCAT's panic handler hides the message of an assert, so print the problems.
fn check(problems: &[String]) {
    println!("{}", problems.join("\n"));
    assert!(problems.is_empty(), "{} problems", problems.len());
}

/// Read every beginning of the braille in the tests for `code`.
fn check_beginnings(code: &str) {
    set_from_braille_prefs(code, &[]);
    let mut problems = vec![];
    for braille in braille_of_tests(code) {
        for (end, _) in braille.char_indices() {
            parse(code, &braille[..end], &mut problems);
        }
    }
    check(&problems);
}

/// Typing braille one cell at a time must always give MathML.
#[test]
fn every_beginning_has_mathml() { check_beginnings("Nemeth"); }

/// The same for UEB
#[test]
fn every_beginning_has_mathml_ueb() { check_beginnings("UEB"); }

/// The same for ASCIIMath
#[test]
fn every_beginning_has_mathml_asciimath() { check_beginnings("ASCIIMath"); }

/// The same for LaTeX
#[test]
fn every_beginning_has_mathml_latex() { check_beginnings("LaTeX"); }

/// Delete or replace each cell of the braille in the tests for `code`. The MathML must not have more than four fewer letters,
/// digits, and cells than without the mistake. With `contractions` in it, it can have ten fewer, because each one is several letters.
fn check_mistakes(code: &str, replacements: &[&str], contractions: &[&str]) {
    set_from_braille_prefs(code, &[]);
    let mut problems = vec![];
    for braille in braille_of_tests(code) {
        let cells = braille.chars().collect::<Vec<char>>();
        let count = count_content(&parse(code, &braille, &mut problems));
        let max_lost = if contractions.iter().any(|contraction| braille.contains(contraction)) { 10 } else { 4 };
        for i in 0..cells.len() {
            for replacement in replacements {
                let before = cells[..i].iter().collect::<String>();
                let after = cells[i + 1..].iter().collect::<String>();
                let wrong = format!("{before}{replacement}{after}");
                let mathml = parse(code, &wrong, &mut problems);
                if count_content(&mathml) + max_lost < count {
                    problems.push(format!("{wrong} (was {braille}) lost something: {mathml}"));
                }
            }
        }
    }
    check(&problems);
}

/// One wrong cell must not make the parser drop the rest of the expression.
/// The cells that can't be read must be in the MathML as text.
#[test]
fn one_mistake_keeps_the_rest() { check_mistakes("Nemeth", &["", "⠻", "⠾", "⠼", "⠹", "⠷"], &[]); }

/// The same for UEB. A mistake that starts grade 1 changes all the contractions after it up to a blank.
#[test]
fn one_mistake_keeps_the_rest_ueb() { check_mistakes("UEB", &["", "⠾", "⠼", "⠜", "⠬", "⠷", "⠰", "⠠"], &["⠐⠞", "⠐⠺", "⠨⠑", "⠨⠝", "⠰⠝", "⠰⠞"]); }

/// The same for ASCIIMath, with characters in place of cells
#[test]
fn one_mistake_keeps_the_rest_asciimath() { check_mistakes("ASCIIMath", &["", "(", ")", "/", "^", "_", "|", "\""], &[]); }

/// The same for LaTeX
#[test]
fn one_mistake_keeps_the_rest_latex() { check_mistakes("LaTeX", &["", "{", "}", "\\", "^", "_", "&", "["], &[]); }

/// Is `mathml` all of `input` as text? The parser gives that back when the input hit its step limit.
fn is_all_text(mathml: &str, input: &str) -> bool {
    let Some(text) = mathml.strip_prefix("<math><mtext>").and_then(|m| m.strip_suffix("</mtext></math>")) else { return false };
    let character = Regex::new("&#x([0-9A-F]+);").unwrap();
    let text = character.replace_all(text, |c: &regex::Captures| char::from_u32(u32::from_str_radix(&c[1], 16).unwrap()).unwrap().to_string());
    let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
    return text == input;
}

/// Read each of `items` many times in a row with `plus` between them, with and without one of the `starts` of a construct before
/// them, and read constructs in each other, with and without mistakes. `nested` is the start and the end of one of those.
/// The time must not grow much faster than the length, whether or not the braille is correct.
/// When a rule reads to the end of the input before it fails, these take seconds. They should take less than 0.1 seconds.
/// When a rule reads a construct again for each level it is in, 20 levels reach the parser's step limit, and the parser gives
/// back the input as text. That is a problem too.
fn check_time(code: &str, items: &[&str], starts: &[&str], plus: &str, nested: (&str, &str)) {
    set_from_braille_prefs(code, &[]);
    let mut problems = vec![];
    parse(code, "⠭", &mut problems);      // read the rules
    let (open, close) = nested;
    let nested = format!("{}⠭{}", open.repeat(20), close.repeat(20));
    for item in items {
        let long = vec![*item; 400 / (item.chars().count() + 1)].join(plus);
        let mut inputs = vec![long.clone(), format!("{long}{close}{plus}⠁"), format!("{close}{plus}{long}")];
        inputs.extend(starts.iter().map(|start| format!("{start}{long}")));
        inputs.extend([nested.clone(), nested.replace('⠭', &format!("⠭{close}")), nested.replace(close, ""), format!("{}{long}", open.repeat(10))]);
        for input in inputs {
            let start = Instant::now();
            let mathml = parse(code, &input, &mut problems);
            if is_all_text(&mathml, &input) {
                problems.push(format!("{} cells hit the step limit: {input}", input.chars().count()));
            }
            if start.elapsed() > Duration::from_secs(1) {
                problems.push(format!("{} cells took {:?}: {input}", input.chars().count(), start.elapsed()));
            }
        }
    }
    check(&problems);
}

/// Long and deeply nested braille must not be slow.
#[test]
fn long_braille_is_fast() {
    check_time("Nemeth", &["⠁⠬⠃", "⠭⠘⠆⠐⠬⠽", "⠹⠁⠌⠃⠼", "⠷⠁⠬⠃⠾", "⠜⠁⠬⠃⠻", "⠐⠭⠣⠱⠻", "⠳⠭⠳", "⠭⠰⠂⠐⠬⠽", "⠎⠊⠝⠀⠭", "⠠⠁⠸⠒⠻⠠⠃"],
               &["⠷", "⠜", "⠹", "⠐"], "⠬", ("⠷⠁⠬⠜⠃⠬", "⠻⠾"));
}

/// The same for UEB
#[test]
fn long_braille_is_fast_ueb() {
    check_time("UEB", &["⠁⠐⠖⠃", "⠭⠰⠔⠼⠃⠐⠖⠽", "⠰⠷⠁⠨⠌⠃⠰⠾", "⠐⠣⠁⠐⠖⠃⠐⠜", "⠰⠩⠁⠐⠖⠃⠰⠬", "⠭⠰⠱", "⠸⠳⠭⠸⠳", "⠎⠊⠝⠀⠭", "⠎⠏⠑⠫⠀⠇⠥⠍⠔⠕⠎⠰⠽", "⠈⠣⠭⠈⠜", "⠠⠐⠣⠁⠀⠃⠠⠐⠜", "⠁⠸⠀⠃"],
               &["⠐⠣", "⠨⠣", "⠰⠩", "⠰⠷", "⠰⠰⠰⠷", "⠸⠳", "⠈⠣", "⠰⠣", "⠠⠐⠣"], "⠐⠖", ("⠐⠣⠁⠐⠖⠰⠩⠃⠐⠖⠰⠷", "⠰⠾⠰⠬⠐⠜"));
}

/// The same for ASCIIMath
#[test]
fn long_asciimath_is_fast() {
    check_time("ASCIIMath", &["a+b", "x^2+y", "a/b", "(a+b)", "sqrt(a+b)", "|x|", "sin x", "text(ab)", "sum_(i=1)^n i", "bb x", "{:a:}", "dx"],
               &["(", "|", "sqrt(", "{:", "\"", "frac", "/"], "+", ("(a+[b+", "])"));
}

/// The same for LaTeX
#[test]
fn long_latex_is_fast() {
    check_time("LaTeX", &["a+b", "x^2+y", r"\frac{a}{b}", r"\left(a+b\right)", r"\sqrt{a+b}", r"\sin x", r"\text{ab}", r"\sum_{i=1}^n i",
                          r"\mathbf{x}", r"\begin{matrix}a&b\\c\end{matrix}", r"a \over b", r"\bf x", r"\buildrel a \over b"],
               &["{", r"\left(", r"\sqrt{", r"\frac{", r"\begin{matrix}", r"\text{", r"\buildrel", "^", r"\substack{", r"\root"], "+",
               (r"\frac{a+\sqrt{b+\left(", r"\right)}}"));
}

/// The same for the siunitx commands in LaTeX, which read their arguments as text and read some of it as math
#[test]
fn long_siunitx_is_fast() {
    check_time("LaTeX", &[r"\qty{1.2e3}{\kilo\metre\per\second}", r"\num{1.23(4)}", r"\si{kg.m/s^2}", r"\qty{x}{\metre\tothe{a+b}}",
                          r"\ang{1;2;3}", r"\qtyrange{1}{2}{\metre}"],
               &[r"\qty{", r"\unit{", r"\num{", r"\qty{1}{"], "+", (r"\num{\frac{a+\qty{b+", r"}{m}}}"));
}

/// The same for mhchem's `\ce` and `\pu` in LaTeX, which read their argument with its own state machines and reads some of it as
/// math
#[test]
fn long_ce_is_fast() {
    check_time("LaTeX", &[r"\ce{2H2 + O2 -> 2H2O}", r"\ce{SO4^2-}", r"\ce{^{14}_{6}C}", r"\ce{A ->[H2O][\Delta] B}",
                          r"\ce{CuSO4*5H2O}", r"\ce{$x$ Na(aq)}", r"\ce{Fe^{II}}", r"\pu{1.2e3 kJ mol-1}", r"\pu{2 kJ//mol}"],
               &[r"\ce{", r"\ce{A ->[", r"\ce{^{", r"\ce{$", r"\pu{", r"\pu{1 m/"], "+", (r"\ce{A ->[\frac{a+\ce{b+", r"}{c}]B}}"));
}

/// Parse `input` on a thread with a 1MB stack, the size of the main thread's stack on Windows: the parse must not
/// overflow the stack. Gives back the MathML.
fn parse_on_small_stack(code: &'static str, input: String) -> String {
    return std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || Braille_to_MathML(&input, code).unwrap_or_default())
        .unwrap()
        .join()
        .unwrap_or_else(|_| panic!("{code}: the parse panicked"));
}

/// Input nested thousands of levels deep doesn't overflow the stack: the parser stops at its stack budget and gives back the
/// input as text. Nesting that real math uses, here 40 levels of scripts, is still read.
#[test]
fn deeply_nested_input_is_safe() {
    let n = 5000;
    let deep = [
        "{".repeat(n),
        "{".repeat(n) + "x" + &"}".repeat(n),
        r"\frac{".repeat(n),
        "x^{".repeat(n),
        r"\left(".repeat(n),
        r"\begin{matrix}".repeat(n),
        r"\text{".to_string() + &"{".repeat(n),
        r"\num{".repeat(n),
        r"\bf x".repeat(10 * n),
    ];
    let deep = deep.into_iter().map(|s| ("LaTeX", s)).chain([
        ("ASCIIMath", "(".repeat(n)),
        ("ASCIIMath", "sqrt ".repeat(n)),
        ("ASCIIMath", "x^(".repeat(n)),
        ("UEB", "⠐⠣⠁".repeat(n)),
        ("UEB", "⠰⠩".repeat(n)),
        ("Nemeth", "⠷".repeat(n)),
        ("Nemeth", "⠜".repeat(n)),
        ("Nemeth", "⠭⠘⠷".repeat(n)),
    ]);
    for (code, input) in deep {
        let start: String = input.chars().take(20).collect();
        let mathml = parse_on_small_stack(code, input);
        assert!(mathml.starts_with("<math><mtext"), "{start}… was not given back as text: {}", &mathml[..mathml.len().min(80)]);
    }
    let scripts = "x^{".repeat(40) + "x" + &"}".repeat(40);
    let mathml = parse_on_small_stack("LaTeX", scripts);
    assert!(mathml.matches("<msup>").count() == 40, "40 levels of scripts were not read: {}", &mathml[..mathml.len().min(80)]);
    // mhchem reads its scripts, and a `$` that isn't closed, without nesting, so these are read (the test is that they
    // don't overflow the stack)
    parse_on_small_stack("LaTeX", r"\ce{".to_string() + &"A^{".repeat(n));
    parse_on_small_stack("LaTeX", r"\ce{$".repeat(n));
    // Flat input isn't nesting, however long it is
    let flat = r"x{}^2 ".repeat(n);
    assert!(!parse_on_small_stack("LaTeX", flat).starts_with("<math><mtext"));
}
